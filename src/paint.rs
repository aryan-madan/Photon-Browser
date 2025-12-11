use crate::layout::LayoutBox;
use fontdue::{
    layout::{CoordinateSystem, Layout, LayoutSettings, TextStyle},
    Font,
};

const FONT_BYTES: &[u8] = include_bytes!("../font.ttf");

pub fn draw(
    frame: &mut [u8],
    boxes: &Vec<LayoutBox>,
    width: u32,
    height: u32,
    url_bar_height: u32,
    url_text: &str,
    scroll_y: f32,
) {
    let font = Font::from_bytes(FONT_BYTES.to_vec(), fontdue::FontSettings::default())
        .expect("Failed to load font.");

    // clear frame
    for chunk in frame.chunks_exact_mut(4) {
        chunk.copy_from_slice(&[255, 255, 255, 255]);
    }

    // draw page
    for item in boxes {
        // apply Scroll Offset
        let draw_y = item.y - scroll_y;

        // culling
        if draw_y + item.height < url_bar_height as f32 || draw_y > height as f32 {
            continue;
        }

        let visible_y_start = draw_y.max(url_bar_height as f32);

        let (br, bg, bb) = item.background_color;
        let box_h = item.height;

        let start_x = item.x.max(0.0) as usize;
        let end_x = (item.x + item.width).min(width as f32) as usize;
        let start_y_px = visible_y_start as usize;
        let end_y_px = (draw_y + box_h).min(height as f32) as usize;

        if start_y_px < end_y_px && start_x < end_x {
            for y in start_y_px..end_y_px {
                for x in start_x..end_x {
                    let idx = (y * width as usize + x) * 4;
                    if idx + 3 < frame.len() {
                        frame[idx] = br;
                        frame[idx + 1] = bg;
                        frame[idx + 2] = bb;
                        frame[idx + 3] = 255;
                    }
                }
            }
        }

        if !item.text.is_empty() {
            let (fr, fg, fb) = item.color;

            let mut layout = Layout::new(CoordinateSystem::PositiveYDown);
            layout.reset(&LayoutSettings {
                x: item.x,
                y: draw_y,
                max_width: Some(item.width),
                ..LayoutSettings::default()
            });
            layout.append(&[&font], &TextStyle::new(&item.text, item.size, 0));

            for glyph in layout.glyphs() {
                let (metrics, bitmap) = font.rasterize(glyph.parent, glyph.key.px);
                for y in 0..metrics.height {
                    for x in 0..metrics.width {
                        let alpha = bitmap[y * metrics.width + x];
                        if alpha == 0 {
                            continue;
                        }

                        let screen_x = glyph.x as usize + x;
                        let screen_y = glyph.y as usize + y;

                        // clip text behind URL bar and screen boundaries
                        if screen_y >= url_bar_height as usize
                            && screen_x < width as usize
                            && screen_y < height as usize
                        {
                            let idx = (screen_y * width as usize + screen_x) * 4;
                            if idx + 3 < frame.len() {
                                let a = alpha as f32 / 255.0;
                                // blend with background
                                let r_new = (a * fr as f32 + (1.0 - a) * br as f32) as u8;
                                let g_new = (a * fg as f32 + (1.0 - a) * bg as f32) as u8;
                                let b_new = (a * fb as f32 + (1.0 - a) * bb as f32) as u8;

                                frame[idx] = r_new;
                                frame[idx + 1] = g_new;
                                frame[idx + 2] = b_new;
                                frame[idx + 3] = 255;
                            }
                        }
                    }
                }
            }
        }
    }
    
    let bar_bg = [50, 50, 50];
    for y in 0..url_bar_height as usize {
        for x in 0..width as usize {
            let idx = (y * width as usize + x) * 4;
            if idx + 3 < frame.len() {
                frame[idx] = bar_bg[0];
                frame[idx + 1] = bar_bg[1];
                frame[idx + 2] = bar_bg[2];
                frame[idx + 3] = 255;
            }
        }
    }

    let input_x = 10;
    let input_y = 6;
    let input_h = url_bar_height as usize - 12;
    let input_w = width as usize - 20;

    for y in input_y..(input_y + input_h) {
        for x in input_x..(input_x + input_w) {
            let idx = (y * width as usize + x) * 4;
            if idx + 3 < frame.len() {
                frame[idx] = 240; 
                frame[idx + 1] = 240;
                frame[idx + 2] = 240;
                frame[idx + 3] = 255;
            }
        }
    }

    // draw url text
    let mut url_layout = Layout::new(CoordinateSystem::PositiveYDown);
    url_layout.reset(&LayoutSettings {
        x: (input_x + 5) as f32,
        y: (input_y + 2) as f32,
        max_width: Some(input_w as f32 - 10.0),
        ..LayoutSettings::default()
    });
    url_layout.append(&[&font], &TextStyle::new(url_text, 16.0, 0));

    for glyph in url_layout.glyphs() {
        let (metrics, bitmap) = font.rasterize(glyph.parent, glyph.key.px);
        for y in 0..metrics.height {
            for x in 0..metrics.width {
                let alpha = bitmap[y * metrics.width + x];
                if alpha == 0 {
                    continue;
                }

                let screen_x = glyph.x as usize + x;
                let screen_y = glyph.y as usize + y;

                if screen_x < width as usize && screen_y < height as usize {
                    let idx = (screen_y * width as usize + screen_x) * 4;
                    if idx + 3 < frame.len() {
                        let a = alpha as f32 / 255.0;
                        let r_new = (a * 0.0 + (1.0 - a) * 240.0) as u8;
                        let g_new = (a * 0.0 + (1.0 - a) * 240.0) as u8;
                        let b_new = (a * 0.0 + (1.0 - a) * 240.0) as u8;
                        frame[idx] = r_new;
                        frame[idx + 1] = g_new;
                        frame[idx + 2] = b_new;
                        frame[idx + 3] = 255;
                    }
                }
            }
        }
    }
}