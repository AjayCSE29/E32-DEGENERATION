//! Small drawing helpers shared by the ported front-end.
use crate::display::{DisplayError, St7735};
use crate::tile::{
    SCREEN_H, SCREEN_W, TILE_H, clear_tile, draw_text_abs, fill_rect_abs, rgb565, storage,
};

pub fn render_frame<F>(display: &mut St7735<'_>, mut draw: F) -> Result<(), DisplayError>
where
    F: FnMut(i32),
{
    let mut tile = 0;
    while tile * TILE_H < SCREEN_H {
        let y0 = tile * TILE_H;
        let y1 = (y0 + TILE_H).min(SCREEN_H);
        clear_tile();
        draw(y0 as i32);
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

pub fn fill_screen(tile_y0: i32, color: (u8, u8, u8)) {
    fill_rect_abs(
        0,
        0,
        SCREEN_W as i32 - 1,
        SCREEN_H as i32 - 1,
        tile_y0,
        rgb565(color.0, color.1, color.2),
    );
}

pub fn draw_wrapped(
    text: &str,
    x: i32,
    y: i32,
    tile_y0: i32,
    color: (u8, u8, u8),
    max_width: i32,
) -> i32 {
    let mut cx = x;
    let mut cy = y;
    for word in text.split(' ') {
        let w = (word.len() as i32) * 6;
        if cx > x && cx + w > x + max_width {
            cx = x;
            cy += 8;
        }
        draw_text_abs(word, cx, cy, tile_y0, rgb565(color.0, color.1, color.2), 1);
        cx += w + 6;
    }
    cy
}

pub fn draw_center(text: &str, y: i32, tile_y0: i32, color: (u8, u8, u8)) {
    let w = (text.len() as i32) * 6;
    let x = (SCREEN_W as i32 - w) / 2;
    draw_text_abs(
        text,
        x.max(0),
        y,
        tile_y0,
        rgb565(color.0, color.1, color.2),
        1,
    );
}
