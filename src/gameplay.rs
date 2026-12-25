//! Flat-plane gameplay runtime: animated Leon, follow camera and HUD.
use libm::{cosf, sinf, sqrtf};

use crate::anim::{AIM, Anim, ClipInfo, IDLE, RELOAD, RUN, SHOOT, TURN, WALKBACK};
use crate::display::{DisplayError, St7735};
use crate::texture::Texture;
use crate::tile::{
    SCREEN_H, SCREEN_W, Stats, TILE_H, Triangle, Vertex, clear_tile, draw_text_abs, fill_rect_abs,
    raster_triangle, rgb565, storage,
};

const WALK_SPEED: f32 = 2025.0;
const RUN_SPEED: f32 = 7200.0;
const BACK_SPEED: f32 = 2400.0;
const TURN_RATE: f32 = 1.745_329_2; // 100 deg/s in radians
const CAM_DISTANCE: f32 = 1100.0;
const CAM_HEIGHT: f32 = 500.0;
const CAM_TARGET_HEIGHT: f32 = 450.0;
const CAM_FOV_F: f32 = 1.804_047_8; // 1 / tan(58 deg / 2)
const ASPECT: f32 = 1.25;
const FRAME_MS: u32 = 1000 / 12;
const PLANE_SIZE: f32 = 24000.0;
const PLANE_CELLS: i32 = 16;
const BOUND: f32 = 11400.0;

#[derive(Copy, Clone, Default)]
pub struct GameInput {
    pub forward: bool,
    pub backward: bool,
    pub turn_left: bool,
    pub turn_right: bool,
    pub run: bool,
    pub aim: bool,
    pub shoot: bool,
    pub reload: bool,
}

#[derive(Copy, Clone)]
struct Camera {
    eye: [f32; 3],
    right: [f32; 3],
    up: [f32; 3],
    fwd: [f32; 3],
}

fn dot(a: [f32; 3], b: [f32; 3]) -> f32 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}
fn cross(a: [f32; 3], b: [f32; 3]) -> [f32; 3] {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}
fn norm(v: [f32; 3]) -> [f32; 3] {
    let l = sqrtf(dot(v, v));
    if l > 1e-6 {
        [v[0] / l, v[1] / l, v[2] / l]
    } else {
        v
    }
}

impl Camera {
    fn follow(x: f32, z: f32, yaw: f32) -> Self {
        let s = sinf(yaw);
        let c = cosf(yaw);
        let target = [x, CAM_TARGET_HEIGHT, z];
        let eye = [
            x - s * CAM_DISTANCE,
            CAM_TARGET_HEIGHT + CAM_HEIGHT,
            z - c * CAM_DISTANCE,
        ];
        let fwd = norm([target[0] - eye[0], target[1] - eye[1], target[2] - eye[2]]);
        let right = norm(cross(fwd, [0.0, 1.0, 0.0]));
        let up = cross(right, fwd);
        Self {
            eye,
            right,
            up,
            fwd,
        }
    }

    fn project(&self, p: [f32; 3], u: f32, v: f32) -> Option<Vertex> {
        let d = [p[0] - self.eye[0], p[1] - self.eye[1], p[2] - self.eye[2]];
        let x = dot(self.right, d);
        let y = dot(self.up, d);
        let w = dot(self.fwd, d);
        if !w.is_finite() || w <= 8.0 {
            return None;
        }
        let sx = (x * (CAM_FOV_F / ASPECT) / w * 0.5 + 0.5) * SCREEN_W as f32;
        let sy = (0.5 - y * CAM_FOV_F / w * 0.5) * SCREEN_H as f32;
        let depth = (w / (w + 12000.0)).clamp(0.001, 0.999);
        Some(Vertex {
            x: sx,
            y: sy,
            z: depth,
            w,
            u,
            v,
        })
    }
}

pub struct Game<'a> {
    anim: Anim<'a>,
    textures: [Texture<'a>; 3],
    plane: Texture<'a>,
    clip: ClipInfo,
    clip_index: usize,
    frame: usize,
    frame_ms: u32,
    action: Option<usize>,
    x: f32,
    z: f32,
    yaw: f32,
    speed: f32,
    hint_ms: u32,
    shoot_was: bool,
    reload_was: bool,
}

impl<'a> Game<'a> {
    pub fn new(anim: Anim<'a>, textures: [Texture<'a>; 3], plane: Texture<'a>) -> Option<Self> {
        let (clip_index, clip) = anim.find_clip(IDLE)?;
        Some(Self {
            anim,
            textures,
            plane,
            clip,
            clip_index,
            frame: 0,
            frame_ms: 0,
            action: None,
            x: 0.0,
            z: 0.0,
            yaw: 0.0,
            speed: 0.0,
            hint_ms: 10_000,
            shoot_was: false,
            reload_was: false,
        })
    }

    pub fn clip_count(&self) -> usize {
        self.anim.clip_count
    }
    pub fn vertex_count(&self) -> usize {
        self.anim.vertex_count
    }
    pub fn triangle_count(&self) -> usize {
        self.anim.triangle_count
    }

    pub fn reset(&mut self) {
        self.action = None;
        self.x = 0.0;
        self.z = 0.0;
        self.yaw = 0.0;
        self.speed = 0.0;
        self.hint_ms = 10_000;
        if let Some((index, clip)) = self.anim.find_clip(IDLE) {
            self.clip_index = index;
            self.clip = clip;
        }
        self.frame = 0;
        self.frame_ms = 0;
        self.shoot_was = false;
        self.reload_was = false;
    }

    fn set_clip(&mut self, hash: u32) {
        if self.clip.hash == hash {
            return;
        }
        if let Some((index, clip)) = self.anim.find_clip(hash) {
            self.clip_index = index;
            self.clip = clip;
            self.frame = 0;
            self.frame_ms = 0;
        }
    }

    pub fn update(&mut self, input: GameInput, dt_ms: u32) {
        let action_active = self.action.is_some();
        let can_move = !input.aim && !action_active;
        let can_turn = input.aim || !action_active;

        let shoot_edge = input.shoot && !self.shoot_was;
        let reload_edge = input.reload && !self.reload_was;
        self.shoot_was = input.shoot;
        self.reload_was = input.reload;

        if !action_active {
            if shoot_edge {
                if let Some((idx, _)) = self.anim.find_clip(SHOOT) {
                    self.action = Some(idx);
                    self.set_clip(SHOOT);
                }
            } else if reload_edge {
                if let Some((idx, _)) = self.anim.find_clip(RELOAD) {
                    self.action = Some(idx);
                    self.set_clip(RELOAD);
                }
            }
        }

        if self.action.is_none() {
            let hash = if input.aim {
                AIM
            } else if input.backward {
                WALKBACK
            } else if input.forward {
                RUN
            } else if input.turn_left || input.turn_right {
                TURN
            } else {
                IDLE
            };
            self.set_clip(hash);
        }

        self.frame_ms += dt_ms;
        while self.frame_ms >= FRAME_MS {
            self.frame_ms -= FRAME_MS;
            if self.frame + 1 < self.clip.frame_count {
                self.frame += 1;
            } else if self.clip.loops {
                self.frame = 0;
            } else {
                self.frame = self.clip.frame_count.saturating_sub(1);
                break;
            }
        }
        if let Some(action) = self.action {
            if action == self.clip_index
                && !self.clip.loops
                && self.frame + 1 >= self.clip.frame_count
            {
                self.action = None;
                let hash = if input.aim { AIM } else { IDLE };
                self.set_clip(hash);
            }
        }

        let dt = dt_ms as f32 / 1000.0;
        if can_turn {
            if input.turn_left {
                self.yaw -= TURN_RATE * dt;
            }
            if input.turn_right {
                self.yaw += TURN_RATE * dt;
            }
        }
        let target = if can_move {
            if input.forward {
                if input.run { RUN_SPEED } else { WALK_SPEED }
            } else if input.backward {
                -BACK_SPEED
            } else {
                0.0
            }
        } else {
            0.0
        };
        let accel = if target.abs() > self.speed.abs() {
            12000.0
        } else {
            16000.0
        };
        if self.speed < target {
            self.speed = (self.speed + accel * dt).min(target);
        } else if self.speed > target {
            self.speed = (self.speed - accel * dt).max(target);
        }
        if self.speed != 0.0 {
            let s = sinf(self.yaw);
            let c = cosf(self.yaw);
            self.x = (self.x + s * self.speed * dt).clamp(-BOUND, BOUND);
            self.z = (self.z + c * self.speed * dt).clamp(-BOUND, BOUND);
        }
        self.hint_ms = self.hint_ms.saturating_sub(dt_ms);
    }

    fn draw_plane(&self, cam: &Camera, tile_y0: i32, stats: &mut Stats) {
        let cell = PLANE_SIZE / PLANE_CELLS as f32;
        let half = PLANE_SIZE * 0.5;
        let mut gz = 0;
        while gz < PLANE_CELLS {
            let z0 = -half + gz as f32 * cell;
            let z1 = z0 + cell;
            let v0 = gz as f32;
            let v1 = v0 + 1.0;
            let mut gx = 0;
            while gx < PLANE_CELLS {
                let x0 = -half + gx as f32 * cell;
                let x1 = x0 + cell;
                let u0 = gx as f32;
                let u1 = u0 + 1.0;
                let p0 = [x0, 0.0, z0];
                let p1 = [x1, 0.0, z0];
                let p2 = [x1, 0.0, z1];
                let p3 = [x0, 0.0, z1];
                let white = [255, 255, 255];
                if let (Some(a), Some(b), Some(c)) = (
                    cam.project(p0, u0, v0),
                    cam.project(p1, u1, v0),
                    cam.project(p2, u1, v1),
                ) {
                    raster_triangle(
                        &Triangle {
                            v: [a, b, c],
                            base: white,
                            blend: false,
                        },
                        tile_y0,
                        Some(&self.plane),
                        true,
                        stats,
                    );
                }
                if let (Some(a), Some(b), Some(c)) = (
                    cam.project(p0, u0, v0),
                    cam.project(p2, u1, v1),
                    cam.project(p3, u0, v1),
                ) {
                    raster_triangle(
                        &Triangle {
                            v: [a, b, c],
                            base: white,
                            blend: false,
                        },
                        tile_y0,
                        Some(&self.plane),
                        true,
                        stats,
                    );
                }
                gx += 1;
            }
            gz += 1;
        }
    }

    fn draw_leon(&self, cam: &Camera, tile_y0: i32, stats: &mut Stats) {
        let s = sinf(self.yaw);
        let c = cosf(self.yaw);
        let mut t = 0;
        while t < self.anim.triangle_count {
            let ia = self.anim.index(t, 0);
            let ib = self.anim.index(t, 1);
            let ic = self.anim.index(t, 2);
            let pa = self.anim.vertex(&self.clip, self.frame, ia);
            let pb = self.anim.vertex(&self.clip, self.frame, ib);
            let pc = self.anim.vertex(&self.clip, self.frame, ic);
            let w = |p: [i16; 3]| -> [f32; 3] {
                let x = p[0] as f32;
                let y = p[1] as f32;
                let z = p[2] as f32;
                [c * x + s * z + self.x, y, -s * x + c * z + self.z]
            };
            let uva = self.anim.uv(t, 0);
            let uvb = self.anim.uv(t, 1);
            let uvc = self.anim.uv(t, 2);
            if let (Some(a), Some(b), Some(cc)) = (
                cam.project(w(pa), uva.0, uva.1),
                cam.project(w(pb), uvb.0, uvb.1),
                cam.project(w(pc), uvc.0, uvc.1),
            ) {
                let mat = self.anim.material(t);
                let base = self.anim.base_color(mat);
                let tex = if mat < 3 {
                    Some(&self.textures[mat])
                } else {
                    None
                };
                raster_triangle(
                    &Triangle {
                        v: [a, b, cc],
                        base,
                        blend: mat < 3,
                    },
                    tile_y0,
                    tex,
                    true,
                    stats,
                );
            }
            t += 1;
        }
    }

    pub fn render<'d>(
        &self,
        display: &mut St7735<'d>,
        stats: &mut Stats,
    ) -> Result<(), DisplayError> {
        let cam = Camera::follow(self.x, self.z, self.yaw);
        let mut tile = 0;
        while tile * TILE_H < SCREEN_H {
            let y0 = tile * TILE_H;
            let y1 = (y0 + TILE_H).min(SCREEN_H);
            clear_tile();
            self.draw_plane(&cam, y0 as i32, stats);
            self.draw_leon(&cam, y0 as i32, stats);
            if self.hint_ms > 0 {
                fill_rect_abs(0, 108, 159, 127, y0 as i32, rgb565(6, 9, 14));
                draw_text_abs(
                    "W/S MOVE A/D TURN E USE",
                    3,
                    SCREEN_H as i32 - 19,
                    y0 as i32,
                    rgb565(140, 150, 165),
                    1,
                );
                draw_text_abs(
                    "J FIRE R RELOAD K AIM",
                    3,
                    SCREEN_H as i32 - 11,
                    y0 as i32,
                    rgb565(140, 150, 165),
                    1,
                );
            }
            let s = storage();
            let pixels = SCREEN_W * (y1 - y0);
            display.write_rgb565_tile(
                0,
                y0 as u16,
                (SCREEN_W - 1) as u16,
                (y1 - 1) as u16,
                &s.color[..pixels],
            )?;
            tile += 1;
        }
        Ok(())
    }
}
