//! Bounded 160x8 (or 160x16) RGB565 tile renderer with tile-local depth.
use crate::texture::Texture;

#[cfg(feature = "tile16")]
pub const TILE_H: usize = 16;
#[cfg(not(feature = "tile16"))]
pub const TILE_H: usize = 8;
pub const TILE_W: usize = 160;
pub const SCREEN_W: usize = 160;
pub const SCREEN_H: usize = 128;
pub const TILE_PIXELS: usize = TILE_W * TILE_H;
pub const TILE_COUNT: usize = (SCREEN_H + TILE_H - 1) / TILE_H;
pub const TILE_COLOR_BYTES: usize = TILE_PIXELS * 2;
pub const TILE_DEPTH_BYTES: usize = TILE_PIXELS * 2;

#[repr(C, align(16))]
pub struct TileStorage {
    pub color: [u16; TILE_PIXELS],
    pub depth: [u16; TILE_PIXELS],
}

static mut TILE_STORAGE: TileStorage = TileStorage {
    color: [0; TILE_PIXELS],
    depth: [u16::MAX; TILE_PIXELS],
};

/// Single-threaded accessor. The embedded runtime is a bare-metal main loop.
pub fn storage() -> &'static mut TileStorage {
    unsafe { &mut *core::ptr::addr_of_mut!(TILE_STORAGE) }
}

#[derive(Copy, Clone, Default)]
pub struct Stats {
    pub triangles_submitted: u32,
    pub triangles_rasterized: u32,
    pub pixels_tested: u32,
    pub pixels_shaded: u32,
    pub depth_rejected: u32,
    pub texture_hits: u32,
    pub texture_misses: u32,
}

pub fn rgb565(r: u8, g: u8, b: u8) -> u16 {
    (((r as u16) >> 3) << 11) | (((g as u16) >> 2) << 5) | ((b as u16) >> 3)
}

pub fn unpack(c: u16) -> (u8, u8, u8) {
    let r = ((c >> 11) & 0x1F) as u8;
    let g = ((c >> 5) & 0x3F) as u8;
    let b = (c & 0x1F) as u8;
    (
        (r << 3) | (r >> 2),
        (g << 2) | (g >> 4),
        (b << 3) | (b >> 2),
    )
}

pub fn clear_tile() {
    let s = storage();
    s.color.fill(0);
    s.depth.fill(u16::MAX);
}

pub fn set_pixel_abs(x: i32, y: i32, tile_y0: i32, c: u16) {
    if x < 0 || y < tile_y0 || x >= SCREEN_W as i32 || y >= tile_y0 + TILE_H as i32 {
        return;
    }
    let idx = (y - tile_y0) as usize * TILE_W + x as usize;
    let s = storage();
    s.color[idx] = c;
}

pub fn blend_pixel_abs(x: i32, y: i32, tile_y0: i32, r: u8, g: u8, b: u8, a: u8) {
    if x < 0 || y < tile_y0 || x >= SCREEN_W as i32 || y >= tile_y0 + TILE_H as i32 || a == 0 {
        return;
    }
    let idx = (y - tile_y0) as usize * TILE_W + x as usize;
    let s = storage();
    let (dr, dg, db) = unpack(s.color[idx]);
    let af = a as u32;
    let ia = 255 - af;
    let nr = ((r as u32 * af + dr as u32 * ia) / 255) as u8;
    let ng = ((g as u32 * af + dg as u32 * ia) / 255) as u8;
    let nb = ((b as u32 * af + db as u32 * ia) / 255) as u8;
    s.color[idx] = rgb565(nr, ng, nb);
}

pub fn fill_rect_abs(x0: i32, y0: i32, x1: i32, y1: i32, tile_y0: i32, c: u16) {
    let mut y = y0;
    while y <= y1 {
        let mut x = x0;
        while x <= x1 {
            set_pixel_abs(x, y, tile_y0, c);
            x += 1;
        }
        y += 1;
    }
}

pub fn blit_texture_abs(
    tex: &Texture,
    dx: i32,
    dy: i32,
    dw: i32,
    dh: i32,
    tile_y0: i32,
    blended: bool,
) {
    if dw <= 0 || dh <= 0 {
        return;
    }
    let mut y = 0;
    while y < dh {
        let sy = ((y as i64 * tex.height as i64) / dh as i64) as u32;
        let mut x = 0;
        while x < dw {
            let sx = ((x as i64 * tex.width as i64) / dw as i64) as u32;
            let (r, g, b, a) = tex.pixel(sx, sy);
            let px = dx + x;
            let py = dy + y;
            if blended {
                blend_pixel_abs(px, py, tile_y0, r, g, b, a);
            } else if a != 0 {
                set_pixel_abs(px, py, tile_y0, rgb565(r, g, b));
            }
            x += 1;
        }
        y += 1;
    }
}

pub fn draw_text_abs(text: &str, x: i32, y: i32, tile_y0: i32, color: u16, scale: i32) {
    let mut cx = x;
    for ch in text.bytes() {
        draw_glyph_abs(ch, cx, y, tile_y0, color, scale);
        cx += 6 * scale;
    }
}

fn draw_glyph_abs(ch: u8, x: i32, y: i32, tile_y0: i32, color: u16, scale: i32) {
    let glyph = glyph(ch);
    let mut row = 0;
    while row < 7 {
        let bits = glyph[row as usize];
        let mut col = 0;
        while col < 5 {
            if bits & (1 << (4 - col)) != 0 {
                let mut yy = 0;
                while yy < scale {
                    let mut xx = 0;
                    while xx < scale {
                        set_pixel_abs(x + col * scale + xx, y + row * scale + yy, tile_y0, color);
                        xx += 1;
                    }
                    yy += 1;
                }
            }
            col += 1;
        }
        row += 1;
    }
}

fn glyph(ch: u8) -> [u8; 7] {
    let c = ch.to_ascii_uppercase();
    match c {
        b'A' => [0x0E, 0x11, 0x11, 0x1F, 0x11, 0x11, 0x11],
        b'B' => [0x1E, 0x11, 0x11, 0x1E, 0x11, 0x11, 0x1E],
        b'C' => [0x0E, 0x11, 0x10, 0x10, 0x10, 0x11, 0x0E],
        b'D' => [0x1E, 0x11, 0x11, 0x11, 0x11, 0x11, 0x1E],
        b'E' => [0x1F, 0x10, 0x10, 0x1E, 0x10, 0x10, 0x1F],
        b'F' => [0x1F, 0x10, 0x10, 0x1E, 0x10, 0x10, 0x10],
        b'G' => [0x0E, 0x11, 0x10, 0x17, 0x11, 0x11, 0x0F],
        b'H' => [0x11, 0x11, 0x11, 0x1F, 0x11, 0x11, 0x11],
        b'I' => [0x1F, 0x04, 0x04, 0x04, 0x04, 0x04, 0x1F],
        b'J' => [0x01, 0x01, 0x01, 0x01, 0x11, 0x11, 0x0E],
        b'K' => [0x11, 0x12, 0x14, 0x18, 0x14, 0x12, 0x11],
        b'L' => [0x10, 0x10, 0x10, 0x10, 0x10, 0x10, 0x1F],
        b'M' => [0x11, 0x1B, 0x15, 0x15, 0x11, 0x11, 0x11],
        b'N' => [0x11, 0x19, 0x15, 0x13, 0x11, 0x11, 0x11],
        b'O' => [0x0E, 0x11, 0x11, 0x11, 0x11, 0x11, 0x0E],
        b'P' => [0x1E, 0x11, 0x11, 0x1E, 0x10, 0x10, 0x10],
        b'Q' => [0x0E, 0x11, 0x11, 0x11, 0x15, 0x12, 0x0D],
        b'R' => [0x1E, 0x11, 0x11, 0x1E, 0x14, 0x12, 0x11],
        b'S' => [0x0F, 0x10, 0x10, 0x0E, 0x01, 0x01, 0x1E],
        b'T' => [0x1F, 0x04, 0x04, 0x04, 0x04, 0x04, 0x04],
        b'U' => [0x11, 0x11, 0x11, 0x11, 0x11, 0x11, 0x0E],
        b'V' => [0x11, 0x11, 0x11, 0x11, 0x11, 0x0A, 0x04],
        b'W' => [0x11, 0x11, 0x11, 0x15, 0x15, 0x1B, 0x11],
        b'X' => [0x11, 0x11, 0x0A, 0x04, 0x0A, 0x11, 0x11],
        b'Y' => [0x11, 0x11, 0x0A, 0x04, 0x04, 0x04, 0x04],
        b'Z' => [0x1F, 0x01, 0x02, 0x04, 0x08, 0x10, 0x1F],
        b'0' => [0x0E, 0x11, 0x13, 0x15, 0x19, 0x11, 0x0E],
        b'1' => [0x04, 0x0C, 0x04, 0x04, 0x04, 0x04, 0x0E],
        b'2' => [0x0E, 0x11, 0x01, 0x02, 0x04, 0x08, 0x1F],
        b'3' => [0x1E, 0x01, 0x01, 0x0E, 0x01, 0x01, 0x1E],
        b'4' => [0x02, 0x06, 0x0A, 0x12, 0x1F, 0x02, 0x02],
        b'5' => [0x1F, 0x10, 0x10, 0x1E, 0x01, 0x01, 0x1E],
        b'6' => [0x0E, 0x10, 0x10, 0x1E, 0x11, 0x11, 0x0E],
        b'7' => [0x1F, 0x01, 0x02, 0x04, 0x08, 0x08, 0x08],
        b'8' => [0x0E, 0x11, 0x11, 0x0E, 0x11, 0x11, 0x0E],
        b'9' => [0x0E, 0x11, 0x11, 0x0F, 0x01, 0x01, 0x0E],
        b'/' => [0x01, 0x01, 0x02, 0x04, 0x08, 0x10, 0x10],
        b'.' => [0x00, 0x00, 0x00, 0x00, 0x00, 0x0C, 0x0C],
        b':' => [0x00, 0x0C, 0x0C, 0x00, 0x0C, 0x0C, 0x00],
        b'-' => [0x00, 0x00, 0x00, 0x1F, 0x00, 0x00, 0x00],
        b'\'' => [0x04, 0x04, 0x08, 0x00, 0x00, 0x00, 0x00],
        b',' => [0x00, 0x00, 0x00, 0x00, 0x04, 0x04, 0x08],
        b'?' => [0x0E, 0x11, 0x01, 0x02, 0x04, 0x00, 0x04],
        b'!' => [0x04, 0x04, 0x04, 0x04, 0x04, 0x00, 0x04],
        b'(' => [0x02, 0x04, 0x08, 0x08, 0x08, 0x04, 0x02],
        b')' => [0x08, 0x04, 0x02, 0x02, 0x02, 0x04, 0x08],
        b'%' => [0x19, 0x1A, 0x02, 0x04, 0x08, 0x0B, 0x13],
        _ => [0; 7],
    }
}

// ---------------- triangle rasterization (deterministic tests)
#[derive(Copy, Clone)]
pub struct Vertex {
    pub x: f32,
    pub y: f32,
    /// Normalized depth in 0..=1 (0 near, 1 far).
    pub z: f32,
    /// Positive view-space distance used for perspective correction.
    pub w: f32,
    pub u: f32,
    pub v: f32,
}

#[derive(Copy, Clone)]
pub struct Triangle {
    pub v: [Vertex; 3],
    /// Base material colour used for untextured parts or texture alpha blending.
    pub base: [u8; 3],
    /// Mix the sampled texture over `base` instead of using the texel directly.
    pub blend: bool,
}

fn edge(a: Vertex, b: Vertex, px: f32, py: f32) -> f32 {
    (b.x - a.x) * (py - a.y) - (b.y - a.y) * (px - a.x)
}

fn top_left(a: Vertex, b: Vertex) -> bool {
    (a.y == b.y && b.x < a.x) || (b.y < a.y)
}

/// Rasterize one triangle into the current tile. Screen coordinates are absolute.
pub fn raster_triangle(
    tri: &Triangle,
    tile_y0: i32,
    tex: Option<&Texture>,
    two_sided: bool,
    stats: &mut Stats,
) {
    stats.triangles_submitted += 1;
    let mut a = tri.v[0];
    let mut b = tri.v[1];
    let mut c = tri.v[2];
    let mut area = (b.x - a.x) * (c.y - a.y) - (c.x - a.x) * (b.y - a.y);
    if area.abs() < 1e-9 {
        return;
    }
    if area < 0.0 {
        if !two_sided {
            return;
        }
        core::mem::swap(&mut b, &mut c);
        area = -area;
    }
    let raw_minx = a.x.min(b.x).min(c.x);
    let raw_maxx = a.x.max(b.x).max(c.x);
    let raw_miny = a.y.min(b.y).min(c.y);
    let raw_maxy = a.y.max(b.y).max(c.y);
    let minx = if raw_minx < 0.0 { 0 } else { raw_minx as i32 };
    let maxx = if raw_maxx > (SCREEN_W - 1) as f32 {
        (SCREEN_W - 1) as i32
    } else {
        raw_maxx as i32 + 1
    };
    let miny = if raw_miny < tile_y0 as f32 {
        tile_y0
    } else {
        raw_miny as i32
    };
    let maxy = if raw_maxy > (tile_y0 + TILE_H as i32 - 1) as f32 {
        tile_y0 + TILE_H as i32 - 1
    } else {
        raw_maxy as i32 + 1
    };
    let maxx = maxx.min((SCREEN_W - 1) as i32);
    let maxy = maxy.min(tile_y0 + TILE_H as i32 - 1);
    if minx > maxx || miny > maxy {
        return;
    }
    let mut y = miny;
    while y <= maxy {
        let mut x = minx;
        while x <= maxx {
            stats.pixels_tested += 1;
            let px = x as f32 + 0.5;
            let py = y as f32 + 0.5;
            let w0 = edge(b, c, px, py);
            let w1 = edge(c, a, px, py);
            let w2 = edge(a, b, px, py);
            let inside = (w0 > 0.0 || (w0 == 0.0 && top_left(b, c)))
                && (w1 > 0.0 || (w1 == 0.0 && top_left(c, a)))
                && (w2 > 0.0 || (w2 == 0.0 && top_left(a, b)));
            if inside {
                let iz0 = 1.0 / a.w;
                let iz1 = 1.0 / b.w;
                let iz2 = 1.0 / c.w;
                let n0 = w0 / area;
                let n1 = w1 / area;
                let n2 = w2 / area;
                let iz = n0 * iz0 + n1 * iz1 + n2 * iz2;
                if iz > 0.0 {
                    let depth = (n0 * a.z * iz0 + n1 * b.z * iz1 + n2 * c.z * iz2) / iz;
                    let z16 = ((depth.clamp(0.0, 1.0) * 65535.0) as u16).max(1);
                    let idx = (y - tile_y0) as usize * TILE_W + x as usize;
                    let s = storage();
                    if z16 < s.depth[idx] {
                        let u = (n0 * a.u * iz0 + n1 * b.u * iz1 + n2 * c.u * iz2) / iz;
                        let v = (n0 * a.v * iz0 + n1 * b.v * iz1 + n2 * c.v * iz2) / iz;
                        let (r, g, bl, alpha) = if let Some(t) = tex {
                            t.sample(u, v)
                        } else {
                            (tri.base[0], tri.base[1], tri.base[2], 255)
                        };
                        let (r, g, bl) = if tex.is_some() && tri.blend && alpha < 255 {
                            let a = alpha as u32;
                            let ia = 255 - a;
                            (
                                ((r as u32 * a + tri.base[0] as u32 * ia) / 255) as u8,
                                ((g as u32 * a + tri.base[1] as u32 * ia) / 255) as u8,
                                ((bl as u32 * a + tri.base[2] as u32 * ia) / 255) as u8,
                            )
                        } else {
                            (r, g, bl)
                        };
                        if alpha != 0 {
                            s.color[idx] = rgb565(r, g, bl);
                            s.depth[idx] = z16;
                            stats.pixels_shaded += 1;
                        }
                    } else {
                        stats.depth_rejected += 1;
                    }
                }
            }
            x += 1;
        }
        y += 1;
    }
    stats.triangles_rasterized += 1;
}
