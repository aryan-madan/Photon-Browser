use crate::layout::LayoutBox;
use fontdue::{
    layout::{CoordinateSystem, Layout, LayoutSettings, TextStyle},
    Font,
};

const FONT_BYTES: &[u8] = include_bytes!("../font.ttf");

pub fn draw(frame: &mut [u8], boxes: &Vec<LayoutBox>, width: u32, height: u32) {
    let font = Font::from_bytes(FONT_BYTES.to_vec(), fontdue::FontSettings::default())
        .expect("Failed to load font. Make sure 'font.ttf' exists and is a valid TTF/OTF file.");

    for byte in frame.iter_mut() { *byte = 255; }

    for item in boxes {
    
        let mut layout = Layout::new(CoordinateSystem::PositiveYDown);
        
        layout.reset(&LayoutSettings {
            x: item.x,
            y: item.y,
           
            max_width: Some(width as f32 - item.x),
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

                    // Ensure we are within the frame boundaries
                    if frame_x < width as usize && frame_y < height as usize {
                        let idx = (frame_y * width as usize + frame_x) * 4;

                        if alpha > 0 {
                            let alpha_f: f32 = alpha as f32 / 255.0;
                            
                            let new_rgb = (255.0f32 * (1.0f32 - alpha_f)).round() as u8;

                            if idx + 3 < frame.len() {
                                frame[idx] = new_rgb;     // R
                                frame[idx + 1] = new_rgb; // G
                                frame[idx + 2] = new_rgb; // B
                                frame[idx + 3] = 255;     // A
                            }
                        }
                    }
                }
            }
        }
    }
}