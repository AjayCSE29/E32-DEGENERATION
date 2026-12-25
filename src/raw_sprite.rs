//! Raw RGBA4444 splash sprites (user-provided Capcom/Airplay logos).
use crate::texture::rd_u16;
use crate::tile::{SCREEN_H, SCREEN_W, blend_pixel_abs};

pub struct Sprite<'a> {
    pub width: i32,
    pub height: i32,
    body: &'a [u8],
    pixels: usize,
}

impl<'a> Sprite<'a> {
    pub fn new(body: &'a [u8]) -> Option<Self> {
        if body.len() < 8 || &body[0..4] != b"E32R" {
            return None;
        }
        let width = rd_u16(body, 4) as i32;
        let height = rd_u16(body, 6) as i32;
        if width <= 0 || height <= 0 || 8 + (width * height) as usize * 2 > body.len() {
            return None;
        }
        Some(Self {
            width,
            height,
            body,
            pixels: 8,
        })
    }

    fn pixel(&self, x: i32, y: i32) -> (u8, u8, u8, u8) {
        let v = rd_u16(self.body, self.pixels + ((y * self.width + x) as usize) * 2);
        let r = ((v >> 12) & 0xF) as u8 * 17;
        let g = ((v >> 8) & 0xF) as u8 * 17;
        let b = ((v >> 4) & 0xF) as u8 * 17;
        let a = (v & 0xF) as u8 * 17;
        (r, g, b, a)
    }

    pub fn draw_center(&self, tile_y0: i32) {
        let x0 = (SCREEN_W as i32 - self.width) / 2;
        let y0 = (SCREEN_H as i32 - self.height) / 2;
        let mut y = 0;
        while y < self.height {
            let mut x = 0;
            while x < self.width {
                let (r, g, b, a) = self.pixel(x, y);
                if a != 0 {
                    blend_pixel_abs(x0 + x, y0 + y, tile_y0, r, g, b, a);
                }
                x += 1;
            }
            y += 1;
        }
    }
}
