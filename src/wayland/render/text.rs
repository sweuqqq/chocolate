use font8x8::{BASIC_FONTS, UnicodeFonts};

pub fn draw(
    pixels: &mut [u32],
    width: u32,
    height: u32,
    x: u32,
    y: u32,
    text: &str,
    color: u32,
    scale: u32,
) {
    let mut cursor_x = x;
    for ch in text.chars() {
        if let Some(glyph) = BASIC_FONTS.get(ch) {
            for (row, &byte) in glyph.iter().enumerate() {
                for col in 0..8 {
                    if (byte >> col) & 1 == 1 {
                        for sy in 0..scale {
                            for sx in 0..scale {
                                let px = cursor_x + (col as u32 * scale) + sx;
                                let py = y + (row as u32 * scale) + sy;
                                if px < width && py < height {
                                    pixels[(py * width + px) as usize] = color;
                                }
                            }
                        }
                    }
                }
            }
        }
        cursor_x += 8 * scale;
    }
}

pub fn width(text: &str, scale: u32) -> u32 {
    (text.chars().count() as u32) * 8 * scale
}
