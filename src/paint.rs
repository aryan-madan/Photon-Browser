use crate::layout::LayoutBox;
use fontdue::{
    layout::{CoordinateSystem, Layout, LayoutSettings, TextStyle},
    Font,
};

const FONT_BYTES: &[u8] = include_bytes!("../font.ttf");

pub fn draw(frame: &mut [u8], boxes: &Vec<LayoutBox>, width: u32, height: u32, url_bar_height: u32, url_text: &str) {
    let font = Font::from_bytes(FONT_BYTES.to_vec(), fontdue::FontSettings::default())
        .expect("Failed to load font. Make sure 'font.ttf' exists and is a valid TTF/OTF file.");

    for y in 0..height {
        for x in 0..width {
            let idx = (y * width + x) as usize * 4;
            if idx + 3 < frame.len() {
                frame[idx] = 255;
                frame[idx + 1] = 255;
                frame[idx + 2] = 255;
                frame[idx + 3] = 255;
            }
        }
    }

    let bar_r = 220;
    let bar_g = 220;
    let bar_b = 220;

    for y in 0..url_bar_height {
        for x in 0..width {
            let idx = (y * width + x) as usize * 4;
            if idx + 3 < frame.len() {
                frame[idx] = bar_r;
                frame[idx + 1] = bar_g;
                frame[idx + 2] = bar_b;
                frame[idx + 3] = 255;
            }
        }
    }

    let bar_text_color = (30, 30, 30);
    let bar_text_size = 18.0;
    let text_start_y = 10.0;
    let text_start_x = 12.0;
    
    let mut url_layout = Layout::new(CoordinateSystem::PositiveYDown);
    url_layout.reset(&LayoutSettings {
        x: text_start_x,
        y: text_start_y,
        max_width: Some(width as f32 - text_start_x - 12.0),
        ..LayoutSettings::default()
    });

    url_layout.append(&[&font], &TextStyle::new(url_text, bar_text_size, 0));

    for glyph in url_layout.glyphs() {
        let (metrics, bitmap) = font.rasterize(glyph.parent, glyph.key.px);
        let start_x = glyph.x as usize;
        let start_y = glyph.y as usize;

        for y in 0..metrics.height {
            for x in 0..metrics.width {
                let alpha = bitmap[y * metrics.width + x];
                let frame_x = start_x + x;
                let frame_y = start_y + y;

                if frame_x < width as usize && frame_y < height as usize {
                    let idx = (frame_y * width as usize + frame_x) * 4;
                    if alpha > 0 {
                        let alpha_f: f32 = alpha as f32 / 255.0;
                        
                        let fg_r = bar_text_color.0 as f32;
                        let fg_g = bar_text_color.1 as f32;
                        let fg_b = bar_text_color.2 as f32;

                        let bg_r = bar_r as f32;
                        let bg_g = bar_g as f32;
                        let bg_b = bar_b as f32;

                        let r_new = (alpha_f * fg_r + (1.0 - alpha_f) * bg_r).round() as u8;
                        let g_new = (alpha_f * fg_g + (1.0 - alpha_f) * bg_g).round() as u8;
                        let b_new = (alpha_f * fg_b + (1.0 - alpha_f) * bg_b).round() as u8;

                        if idx + 3 < frame.len() {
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


    const BG_R: f32 = 255.0;
    const BG_G: f32 = 255.0;
    const BG_B: f32 = 255.0;

    for item in boxes {
        let fg_r = item.color.0 as f32;
        let fg_g = item.color.1 as f32;
        let fg_b = item.color.2 as f32;
    
        let mut layout = Layout::new(CoordinateSystem::PositiveYDown);
        
        layout.reset(&LayoutSettings {
            x: item.x,
            y: item.y,
           
            max_width: Some(width as f32 - item.x - 12.0),
            ..LayoutSettings::default()
        });

        layout.append(
            &[&font],
            &TextStyle::new(&item.text, item.size, 0),
        );

        for glyph in layout.glyphs() {

            let (metrics, bitmap) = font.rasterize(glyph.parent, glyph.key.px);

            let start_x = glyph.x as usize;
            let start_y = glyph.y as usize;
            
            for y in 0..metrics.height {
                for x in 0..metrics.width {
                    let alpha = bitmap[y * metrics.width + x];
                    let frame_x = start_x + x;
                    let frame_y = start_y + y;

                    if frame_x < width as usize && frame_y < height as usize {
                        let idx = (frame_y * width as usize + frame_x) * 4;

                        if alpha > 0 {
                            let alpha_f: f32 = alpha as f32 / 255.0;
                            
                            let r_new = (alpha_f * fg_r + (1.0 - alpha_f) * BG_R).round() as u8;
                            let g_new = (alpha_f * fg_g + (1.0 - alpha_f) * BG_G).round() as u8;
                            let b_new = (alpha_f * fg_b + (1.0 - alpha_f) * BG_B).round() as u8;

                            if idx + 3 < frame.len() {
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
}