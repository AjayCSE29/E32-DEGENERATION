//! Recovered communications dialogue with LEON/HUNNIGAN portraits.
use crate::display::{DisplayError, St7735};
use crate::text::TextPack;
use crate::texture::Texture;
use crate::tile::{blit_texture_abs, draw_text_abs, fill_rect_abs, rgb565};
use crate::ui::{draw_wrapped, fill_screen, render_frame};

const HEADER: (u8, u8, u8) = (20, 36, 54);
const PANEL: (u8, u8, u8) = (16, 26, 42);
const BORDER: (u8, u8, u8) = (60, 100, 130);
const TEXT: (u8, u8, u8) = (235, 238, 245);

pub struct Dialogue<'a> {
    text: TextPack<'a>,
    leon: Texture<'a>,
    hunnigan: Texture<'a>,
    pub index: usize,
    t_ms: u32,
    done: bool,
}

impl<'a> Dialogue<'a> {
    pub fn new(text: TextPack<'a>, leon: Texture<'a>, hunnigan: Texture<'a>) -> Self {
        Self {
            text,
            leon,
            hunnigan,
            index: 0,
            t_ms: 0,
            done: false,
        }
    }

    fn duration_ms(&self) -> u32 {
        let line = self.text.get(crate::text::DIALOGUE + self.index * 2 + 1);
        let base = 1600 + (line.len() as u32) * 1000 / 26;
        base.clamp(2800, 8000)
    }

    pub fn update(&mut self, dt_ms: u32, advance: bool, skip: bool) {
        if self.done {
            return;
        }
        if skip {
            self.done = true;
            return;
        }
        self.t_ms += dt_ms;
        if advance || self.t_ms >= self.duration_ms() {
            self.index += 1;
            self.t_ms = 0;
            if self.index >= crate::text::DIALOGUE_COUNT {
                self.index = crate::text::DIALOGUE_COUNT - 1;
                self.done = true;
            }
        }
    }

    pub fn done(&self) -> bool {
        self.done
    }

    pub fn render<'d>(&self, display: &mut St7735<'d>) -> Result<(), DisplayError> {
        let speaker = self.text.get(crate::text::DIALOGUE + self.index * 2);
        let line = self.text.get(crate::text::DIALOGUE + self.index * 2 + 1);
        render_frame(display, |ty| {
            fill_screen(ty, (12, 18, 30));
            fill_rect_abs(0, 0, 159, 11, ty, rgb565(HEADER.0, HEADER.1, HEADER.2));
            draw_text_abs(
                self.text.get(crate::text::COMMUNICATIONS),
                3,
                1,
                ty,
                rgb565(130, 210, 225),
                1,
            );
            draw_text_abs("M1", 148, 1, ty, rgb565(120, 150, 170), 1);

            let portrait = if speaker == "HUNNIGAN" {
                &self.hunnigan
            } else {
                &self.leon
            };
            blit_texture_abs(portrait, 4, 14, 64, 64, ty, true);
            fill_rect_abs(3, 13, 68, 13, ty, rgb565(BORDER.0, BORDER.1, BORDER.2));
            fill_rect_abs(3, 78, 68, 78, ty, rgb565(BORDER.0, BORDER.1, BORDER.2));
            fill_rect_abs(3, 13, 3, 78, ty, rgb565(BORDER.0, BORDER.1, BORDER.2));
            fill_rect_abs(68, 13, 68, 78, ty, rgb565(BORDER.0, BORDER.1, BORDER.2));

            fill_rect_abs(72, 14, 156, 112, ty, rgb565(PANEL.0, PANEL.1, PANEL.2));
            fill_rect_abs(72, 14, 156, 14, ty, rgb565(BORDER.0, BORDER.1, BORDER.2));
            fill_rect_abs(72, 112, 156, 112, ty, rgb565(BORDER.0, BORDER.1, BORDER.2));
            fill_rect_abs(72, 14, 72, 112, ty, rgb565(BORDER.0, BORDER.1, BORDER.2));
            fill_rect_abs(156, 14, 156, 112, ty, rgb565(BORDER.0, BORDER.1, BORDER.2));
            let colour = if speaker == "HUNNIGAN" {
                (140, 220, 235)
            } else {
                (245, 220, 150)
            };
            draw_text_abs(speaker, 76, 16, ty, rgb565(colour.0, colour.1, colour.2), 1);
            draw_wrapped(line, 76, 28, ty, TEXT, 76);

            draw_text_abs(
                "E/ENTER NEXT  ESC SKIP",
                30,
                116,
                ty,
                rgb565(110, 120, 135),
                1,
            );
            let n = crate::text::DIALOGUE_COUNT as u32;
            let frac = (self.index as u32 * 100 / n) as i32;
            fill_rect_abs(0, 126, 159, 127, ty, rgb565(10, 20, 30));
            fill_rect_abs(0, 126, frac * 159 / 100, 127, ty, rgb565(80, 180, 200));
        })
    }
}
