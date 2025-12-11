use crate::document::Node;
use std::collections::HashMap;

#[derive(Clone, Debug)]
pub struct LayoutBox {
    pub x: f32,
    pub y: f32,
    pub width: f32,
    pub height: f32,
    pub text: String,
    pub size: f32,
    pub color: (u8, u8, u8),
    pub background_color: (u8, u8, u8),
    pub node_id: String, // for identifying clickable elements
 }

 fn parse_color(s: &str) -> (u8, u8, u8) {
    let parts: Vec<u8> = s.split(',')
        .filter_map(|p| p.trim().parse().ok())
        .collect();
    (
        parts.get(0).copied().unwrap_or(0),
        parts.get(1).copied().unwrap_or(0),
        parts.get(2).copied().unwrap_or(0),
    )
 }

 pub fn make(
    root: &Node,
    stylemap: &HashMap<String, HashMap<String, String>>,
    width: f32,
    height: f32,
    url_bar_offset: f32,
 ) -> Vec<LayoutBox> {
    let mut out: Vec<LayoutBox> = vec![];
    let mut cursor_y = url_bar_offset + 16.0;

    fn walk(
        node: &Node,
        stylemap: &HashMap<String, HashMap<String, String>>,
        cursor: &mut f32,
        out: &mut Vec<LayoutBox>,
        parent_width: f32,
        node_path: &str,
    ) {
        let style = stylemap
            .get(&node.name)
            .cloned()
            .or_else(|| stylemap.get("default").cloned())
            .unwrap_or_default();

        let size = style
            .get("size")
            .and_then(|s| s.parse::<f32>().ok())
            .unwrap_or(16.0);
        
        let padding = style
            .get("padding")
            .and_then(|s| s.parse::<f32>().ok())
            .unwrap_or(0.0);

        let color = parse_color(style.get("color").map(|s| s.as_str()).unwrap_or("0, 0, 0"));

        let bg_color = parse_color(
            style
                .get("background-color")
                .map(|s| s.as_str())
                .unwrap_or("255, 255, 255"),
        );

        let display = style.get("display").map(|s| s.as_str()).unwrap_or("block");

        if display == "none" {
            return;
        }

        if node.name == "text" {
            let text = node.value.trim();
            if !text.is_empty() {
                out.push(LayoutBox {
                    x: 12.0 + padding,
                    y: *cursor,
                    width: parent_width - 24.0 - (padding * 2.0),
                    height: size + 6.0,
                    text: text.to_string(),
                    size,
                    color,
                    background_color: bg_color,
                    node_id: node_path.to_string(),
                });
                *cursor += size + 8.0 + (padding * 2.0);
            }
            return;
        }

        *cursor += padding;
        if node.name == "img" {
            let img_width = 100.0;
            let img_height = 100.0;
            out.push(LayoutBox {
                x: 12.0 + padding,
                y: *cursor,
                width: img_width,
                height: img_height,
                text: format!("[IMG: {}]", node.attributes.get("src").unwrap_or(&"".to_string())),
                size: 12.0,
                color: (100, 100, 100),
                background_color: (230, 230, 230),
                node_id: node_path.to_string(),
            });
            *cursor += img_height + 8.0 + (padding * 2.0);
            return;
        }

        if node.name == "a" && node.attributes.contains_key("href") {
            let link_color = (0, 0, 255);

            for (i, child) in node.children.iter().enumerate() {
                if child.name == "text" {
                    let text = child.value.trim();
                    if !text.is_empty() {
                        out.push(LayoutBox {
                            x: 12.0 + padding,
                            y: *cursor,
                            width: parent_width - 24.0 - (padding * 2.0),
                            height: size + 6.0,
                            text: text.to_string(),
                            size,
                            color: link_color,
                            background_color: bg_color,
                            node_id: format!("{}[{}]", node_path, i),
                        });
                        *cursor += size + 8.0;
                    }
                } else {
                    walk(child, stylemap, cursor, out, parent_width, &format!("{}[{}]", node_path, i));
                }
            }
            *cursor += padding;
            return;
        }

        for (i, child) in node.children.iter().enumerate() {
            walk(
                child,
                stylemap,
                cursor,
                out,
                parent_width,
                &format!("{}[{}]", node_path, i),
            );
        }
        
        *cursor += padding;
    }

    walk(root, stylemap, &mut cursor_y, &mut out, width, "root");
    out
 }