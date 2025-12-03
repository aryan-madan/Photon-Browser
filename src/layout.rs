use crate::document::Node;
use std::collections::HashMap;

#[derive(Clone)]
#[allow(dead_code)]
pub struct LayoutBox {
    pub x: f32,
    pub y: f32,
    pub text: String,
    pub size: f32,
}

pub fn make(root: &Node, stylemap: &HashMap<String, HashMap<String, String>>, _width: f32, _height: f32) -> Vec<LayoutBox> {
    let mut out: Vec<LayoutBox> = vec![];
    let mut cursor_y: f32 = 16.0;

    fn walk(node: &Node, stylemap: &HashMap<String, HashMap<String, String>>, cursor: &mut f32, out: &mut Vec<LayoutBox>) {
        if node.name == "text" {
            let text = node.value.clone();
            out.push(LayoutBox { x: 12.0, y: *cursor, text, size: 16.0 });
            *cursor += 20.0;
            return;
        }

        let size = stylemap.get(&node.name)
            .and_then(|m| m.get("size"))
            .and_then(|s| s.parse::<f32>().ok())
            .unwrap_or(16.0);

        if !node.value.is_empty() {
            out.push(LayoutBox { x: 12.0, y: *cursor, text: node.value.clone(), size });
            *cursor += size + 8.0;
        }

        for child in &node.children {
            walk(child, stylemap, cursor, out);
        }
    }

    walk(root, stylemap, &mut cursor_y, &mut out);
    out
}
