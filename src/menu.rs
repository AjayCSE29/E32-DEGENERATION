//! Menu-only runtime using the recovered Phase 4D assets and layout metadata.
use crate::display::{DisplayError, St7735};
use crate::instrumentation::{FrameMetrics, cycles};
use crate::texture::Texture;
use crate::tile::{
    SCREEN_H, SCREEN_W, TILE_H, blit_texture_abs, clear_tile, draw_text_abs, fill_rect_abs, rgb565,
    storage,
};

pub const HASH_LOGO: u32 = 0x4c849e4e;
pub const HASH_SMALL: u32 = 0xb6a3487b;
pub const HASH_WIDE: u32 = 0xf5e82238;

pub struct MenuTextures<'a> {
    pub logo: Texture<'a>,
    pub small: Texture<'a>,
    pub wide: Texture<'a>,
}

#[derive(Copy, Clone, PartialEq)]
pub enum MenuState {
    Title,
    MainMenu,
    Loading,
    Handoff,
}

#[derive(Copy, Clone, PartialEq)]
pub enum MenuAction {
    None,
    StartGame,
}

#[derive(Copy, Clone, PartialEq)]
pub enum Key {
    Up,
    Down,
    Confirm,
    Back,
}

pub const ITEMS: [&str; 6] = [
    "CONTINUE",
    "NEW GAME",
    "LOAD GAME",
    "OPTIONS",
    "EXTRAS",
    "WEB SITE",
];

pub struct Menu {
    pub state: MenuState,
    pub selected: usize,
    pub fade: f32,
    pub message: &'static str,
    message_ms: u32,
}

impl Menu {
    pub const fn new() -> Self {
        Self {
            state: MenuState::MainMenu,
            selected: 1,
            fade: 0.0,
            message: "",
            message_ms: 0,
        }
    }

    /// State machine mirroring the Phase 4D flow. Input keys are E32_TEST_BINDING.
    pub fn handle(&mut self, key: Key) -> MenuAction {
        match self.state {
            MenuState::Title => {
                if key == Key::Confirm {
                    self.state = MenuState::MainMenu;
                }
                MenuAction::None
            }
            MenuState::MainMenu => match key {
                Key::Up => {
                    self.selected = (self.selected + ITEMS.len() - 1) % ITEMS.len();
                    self.message = "";
                    MenuAction::None
                }
                Key::Down => {
                    self.selected = (self.selected + 1) % ITEMS.len();
                    self.message = "";
                    MenuAction::None
                }
                Key::Confirm => match ITEMS[self.selected] {
                    "NEW GAME" => {
                        self.state = MenuState::Loading;
                        self.fade = 0.0;
                        MenuAction::StartGame
                    }
                    "CONTINUE" | "LOAD GAME" => {
                        self.message = "NO SAVE DATA";
                        self.message_ms = 2500;
                        MenuAction::None
                    }
                    "OPTIONS" => {
                        self.message = "OPTIONS: UNAVAILABLE";
                        self.message_ms = 2500;
                        MenuAction::None
                    }
                    "EXTRAS" => {
                        self.message = "EXTRAS: UNAVAILABLE";
                        self.message_ms = 2500;
                        MenuAction::None
                    }
                    _ => {
                        self.message = "WEB SITE: UNAVAILABLE";
                        self.message_ms = 2500;
                        MenuAction::None
                    }
                },
                Key::Back => {
                    self.state = MenuState::Title;
                    MenuAction::None
                }
            },
            MenuState::Loading => {
                if key == Key::Back {
                    self.state = MenuState::MainMenu;
                }
                MenuAction::None
            }
            MenuState::Handoff => MenuAction::None,
        }
    }

    pub fn update(&mut self, dt_ms: u32) {
        if self.state == MenuState::Loading {
            self.fade = (self.fade + dt_ms as f32 / 625.0).min(1.0);
        }
        if self.message_ms > 0 {
            self.message_ms = self.message_ms.saturating_sub(dt_ms);
            if self.message_ms == 0 {
                self.message = "";
            }
        }
    }

    pub fn render<'d>(
        &self,
        display: &mut St7735<'d>,
        tex: &MenuTextures,
        metrics: &mut FrameMetrics,
    ) -> Result<(), DisplayError> {
        metrics.tiles = 0;
        metrics.tile_render_cycles = 0;
        metrics.spi_transfer_cycles = 0;
        let t_frame = cycles();
        let mut tile = 0;
        while tile * TILE_H < SCREEN_H {
            let y0 = tile * TILE_H;
            let y1 = (y0 + TILE_H).min(SCREEN_H);
            let t0 = cycles();
            clear_tile();
            match self.state {
                MenuState::Title => self.draw_title(y0 as i32, tex),
                MenuState::MainMenu => self.draw_main(y0 as i32, tex),
                MenuState::Loading => self.draw_loading(y0 as i32, tex),
                MenuState::Handoff => self.draw_handoff(y0 as i32),
            }
            let t1 = cycles();
            metrics.tile_render_cycles =
                metrics.tile_render_cycles.wrapping_add(t1.wrapping_sub(t0));
            let s = storage();
            let pixels = (SCREEN_W * (y1 - y0)) as usize;
            let t2 = cycles();
            display.write_rgb565_tile(
                0,
                y0 as u16,
                (SCREEN_W - 1) as u16,
                (y1 - 1) as u16,
                &s.color[..pixels],
            )?;
            let t3 = cycles();
            metrics.spi_transfer_cycles = metrics
                .spi_transfer_cycles
                .wrapping_add(t3.wrapping_sub(t2));
            metrics.tiles += 1;
            tile += 1;
        }
        metrics.total_cycles = cycles().wrapping_sub(t_frame);
        Ok(())
    }

    fn draw_title(&self, ty0: i32, tex: &MenuTextures) {
        let bg = rgb565(3, 4, 7);
        fill_rect_abs(0, 0, (SCREEN_W - 1) as i32, (SCREEN_H - 1) as i32, ty0, bg);
        // Phase 4D: fit_sprite(logo,128,64) -> 128x64 at x=16,y=10.
        blit_texture_abs(&tex.logo, 16, 10, 128, 64, ty0, true);
        draw_text_abs("RESIDENT EVIL", 14, 80, ty0, rgb565(210, 210, 218), 1);
        draw_text_abs("DEGENERATION", 14, 91, ty0, rgb565(200, 200, 210), 1);
        fill_rect_abs(0, 108, (SCREEN_W - 1) as i32, 119, ty0, rgb565(18, 20, 26));
        draw_text_abs("MAIN MENU", 24, 109, ty0, rgb565(230, 220, 190), 1);
        draw_text_abs("ENTER / F", 36, 120, ty0, rgb565(170, 175, 188), 1);
    }

    fn draw_main(&self, ty0: i32, tex: &MenuTextures) {
        let bg = rgb565(10, 14, 20);
        fill_rect_abs(0, 0, (SCREEN_W - 1) as i32, (SCREEN_H - 1) as i32, ty0, bg);
        // Host landscape layout: centre-cropped wide backdrop, native logo at top.
        blit_texture_abs(&tex.wide, -48, 0, 256, 64, ty0, true);
        blit_texture_abs(&tex.logo, 16, 0, 128, 64, ty0, true);
        fill_rect_abs(0, 64, (SCREEN_W - 1) as i32, 72, ty0, rgb565(18, 24, 34));
        fill_rect_abs(0, 72, (SCREEN_W - 1) as i32, 72, ty0, rgb565(60, 72, 88));
        draw_text_abs("MAIN MENU", 4, 64, ty0, rgb565(235, 225, 195), 1);
        let status = if self.message.is_empty() {
            "UP/DOWN ENTER ESC"
        } else {
            self.message
        };
        let sw = (status.len() as i32) * 6;
        let sx = (SCREEN_W as i32 - sw - 3).max(52);
        let sc = if self.message.is_empty() {
            (120, 128, 142)
        } else {
            (235, 150, 135)
        };
        draw_text_abs(status, sx, 65, ty0, rgb565(sc.0, sc.1, sc.2), 1);

        let normal_bg = rgb565(50, 50, 50);
        let normal_fg = rgb565(255, 255, 255);
        let sel_bg = rgb565(150, 150, 150);
        let sel_fg = rgb565(255, 255, 80);
        let mut i = 0;
        while i < ITEMS.len() {
            let y = 74 + (i as i32) * 9;
            let bgc = if i == self.selected {
                sel_bg
            } else {
                normal_bg
            };
            let fg = if i == self.selected {
                sel_fg
            } else {
                normal_fg
            };
            fill_rect_abs(12, y, 147, y + 8, ty0, bgc);
            if i == self.selected {
                fill_rect_abs(12, y, 14, y + 8, ty0, rgb565(220, 190, 90));
            }
            draw_text_abs(ITEMS[i], 20, y - 1, ty0, fg, 1);
            i += 1;
        }
    }

    fn draw_loading(&self, ty0: i32, tex: &MenuTextures) {
        let bg = rgb565(3, 4, 7);
        fill_rect_abs(0, 0, (SCREEN_W - 1) as i32, (SCREEN_H - 1) as i32, ty0, bg);
        blit_texture_abs(&tex.small, 60, 18, 40, 40, ty0, true);
        draw_text_abs("LOADING", 34, 62, ty0, rgb565(220, 220, 228), 1);
        // Phase 4D bar: outline [16,80,143,83], fill 18..18+124*fade at y=81..82.
        fill_rect_abs(16, 80, 143, 80, ty0, rgb565(128, 128, 128));
        fill_rect_abs(16, 83, 143, 83, ty0, rgb565(128, 128, 128));
        fill_rect_abs(16, 80, 16, 83, ty0, rgb565(128, 128, 128));
        fill_rect_abs(143, 80, 143, 83, ty0, rgb565(128, 128, 128));
        let w = (self.fade * 124.0) as i32;
        if w > 0 {
            fill_rect_abs(18, 81, 18 + w, 82, ty0, rgb565(255, 255, 255));
        }
        draw_text_abs("NEW GAME", 14, 92, ty0, rgb565(190, 190, 200), 1);
    }

    fn draw_handoff(&self, ty0: i32) {
        fill_rect_abs(
            0,
            0,
            (SCREEN_W - 1) as i32,
            (SCREEN_H - 1) as i32,
            ty0,
            rgb565(3, 4, 7),
        );
        draw_text_abs("LEVEL 1", 46, 48, ty0, rgb565(220, 220, 230), 1);
        draw_text_abs("HANDOFF STUB", 28, 60, ty0, rgb565(180, 180, 190), 1);
        draw_text_abs("NOT PORTED", 34, 76, ty0, rgb565(200, 120, 110), 1);
    }
}
