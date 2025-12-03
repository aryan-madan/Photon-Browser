use crate::document::Node;
use std::collections::HashMap;

#[derive(Clone)]
#[allow(dead_code)]
pub struct LayoutBox {
    pub x: f32,
    pub y: f32,
    pub text: String,
    pub size: f32,
    pub color: (u8, u8, u8),
}

fn parse_color(color_str: &str) -> (u8, u8, u8) {
    let parts: Vec<u8> = color_str.split(',')
        .filter_map(|s| s.trim().parse::<u8>().ok())
        .collect();
    
    if parts.len() == 3 {
        (parts[0], parts[1], parts[2])
    } else {
        (0, 0, 0)
    }
}

pub fn make(root: &Node, stylemap: &HashMap<String, HashMap<String, String>>, _width: f32, _height: f32, url_bar_height: f32) -> Vec<LayoutBox> {
    let mut out: Vec<LayoutBox> = vec![];
    let mut cursor_y: f32 = url_bar_height + 16.0; 

    let empty_map = HashMap::new();
    let default_style = stylemap.get("default").unwrap_or(&empty_map);

    fn walk(node: &Node, stylemap: &HashMap<String, HashMap<String, String>>, cursor: &mut f32, out: &mut Vec<LayoutBox>, default_style: &HashMap<String, String>) {
        
        let node_style = stylemap.get(&node.name).unwrap_or(default_style);

        let size = node_style.get("size")
            .and_then(|s| s.parse::<f32>().ok())
            .unwrap_or(16.0);
        
        let color = node_style.get("color")
            .map(|s| parse_color(s))
            .unwrap_or((0, 0, 0));

        if node.name == "text" {
            let text = node.value.clone();
            out.push(LayoutBox { x: 12.0, y: *cursor, text, size, color });
            *cursor += size + 8.0; 
            return;
        }

        if !node.value.is_empty() {
            out.push(LayoutBox { x: 12.0, y: *cursor, text: node.value.clone(), size, color });
            *cursor += size + 8.0;
        }

        for child in &node.children {
            walk(child, stylemap, cursor, out, default_style);
        }
    }

    walk(root, stylemap, &mut cursor_y, &mut out, default_style);
    out
}