use crate::document::Node;
use std::collections::HashMap;

type Specificity = (u32, u32, u32); // (id, class, tag)
type TagStyles = HashMap<String, HashMap<String, String>>;
type Rule = (Specificity, String, HashMap<String, String>); // (specificity, selector, properties)

fn merge_rules(existing: &mut HashMap<String, String>, new: HashMap<String, String>) {
    for (prop, val) in new {
        existing.insert(prop, val);
    }
}

fn parse_color(value: &str) -> String {
    let value = value.trim().to_lowercase();
    
    // Named colors
    match value.as_str() {
        "black" => return "0, 0, 0".to_string(),
        "white" => return "255, 255, 255".to_string(),
        "gray" | "grey" => return "128, 128, 128".to_string(),
        "lightgray" | "lightgrey" => return "211, 211, 211".to_string(),
        "red" => return "255, 0, 0".to_string(),
        "green" => return "0, 128, 0".to_string(),
        "blue" => return "0, 0, 255".to_string(),
        "yellow" => return "255, 255, 0".to_string(),
        "cyan" => return "0, 255, 255".to_string(),
        "magenta" => return "255, 0, 255".to_string(),
        _ => {}
    }
    
    // Hex colors
    if value.starts_with('#') {
        let hex = value.trim_start_matches('#');
        if hex.len() == 3 {
            let r = u8::from_str_radix(&hex[0..1].repeat(2), 16).unwrap_or(0);
            let g = u8::from_str_radix(&hex[1..2].repeat(2), 16).unwrap_or(0);
            let b = u8::from_str_radix(&hex[2..3].repeat(2), 16).unwrap_or(0);
            return format!("{}, {}, {}", r, g, b);
        } else if hex.len() == 6 {
            let r = u8::from_str_radix(&hex[0..2], 16).unwrap_or(0);
            let g = u8::from_str_radix(&hex[2..4], 16).unwrap_or(0);
            let b = u8::from_str_radix(&hex[4..6], 16).unwrap_or(0);
            return format!("{}, {}, {}", r, g, b);
        }
    }
    
    // RGB format
    if value.starts_with("rgb") {
        return value;
    }
    
    "0, 0, 0".to_string()
}

fn parse_selector(selector: &str) -> (String, Specificity) {
    let selector = selector.trim();
    let mut specificity = (0, 0, 0);
    let mut tag_name = String::new();

    // Count IDs
    specificity.0 = selector.matches('#').count() as u32;
    
    // Count classes
    specificity.1 = selector.matches('.').count() as u32;
    
    // Extract tag name (before # or .)
    if let Some(id_pos) = selector.find('#') {
        tag_name = selector[..id_pos].trim().to_string();
    } else if let Some(class_pos) = selector.find('.') {
        tag_name = selector[..class_pos].trim().to_string();
    } else {
        tag_name = selector.split(':').next().unwrap_or("").trim().to_string();
    }
    
    // Count tag if present
    if !tag_name.is_empty() && tag_name.chars().all(|c| c.is_alphabetic() || c == '-') {
        specificity.2 = 1;
    }

    if tag_name.is_empty() {
        tag_name = "*".to_string(); // Universal selector
    }

    (tag_name, specificity)
}

fn matches_selector(node: &Node, selector: &str) -> bool {
    let selector = selector.trim();
    
    // Universal selector
    if selector == "*" {
        return true;
    }
    
    // ID selector
    if selector.starts_with('#') {
        let id = selector.trim_start_matches('#');
        return node.attributes.get("id").map(|v| v == id).unwrap_or(false);
    }
    
    // Class selector
    if selector.starts_with('.') {
        let class = selector.trim_start_matches('.');
        return node
            .attributes
            .get("class")
            .map(|classes| classes.split_whitespace().any(|c| c == class))
            .unwrap_or(false);
    }
    
    // Combined selector (tag.class or tag#id)
    if selector.contains('.') {
        let parts: Vec<&str> = selector.split('.').collect();
        if parts.len() == 2 {
            let tag = parts[0];
            let class = parts[1];
            return node.name == tag
                && node
                    .attributes
                    .get("class")
                    .map(|classes| classes.split_whitespace().any(|c| c == class))
                    .unwrap_or(false);
        }
    }
    
    if selector.contains('#') {
        let parts: Vec<&str> = selector.split('#').collect();
        if parts.len() == 2 {
            let tag = parts[0];
            let id = parts[1];
            return (tag.is_empty() || node.name == tag)
                && node.attributes.get("id").map(|v| v == id).unwrap_or(false);
        }
    }
    
    // Tag selector
    node.name == selector
}

fn parse_css(css: &str) -> Vec<Rule> {
    let mut rules: Vec<Rule> = vec![];
    let css_clean = css.trim().replace('\n', " ").replace('\r', "");

    for rule_block in css_clean.split('}').filter(|s| !s.trim().is_empty()) {
        if let Some((selector_block, properties_block)) = rule_block.split_once('{') {
            let mut properties = HashMap::new();
            
            for declaration in properties_block.split(';').filter(|s| !s.trim().is_empty()) {
                if let Some((property, value)) = declaration.split_once(':') {
                    let property = property.trim().to_lowercase();
                    let value = value.trim();

                    if property == "font-size" {
                        if value.ends_with("em") {
                            if let Ok(factor) = value.trim_end_matches("em").parse::<f32>() {
                                properties.insert("size".into(), (factor * 16.0).to_string());
                            }
                        } else if value.ends_with("px") {
                            let val = value.trim_end_matches("px").to_string();
                            properties.insert("size".into(), val);
                        } else if let Ok(num) = value.parse::<f32>() {
                            properties.insert("size".into(), num.to_string());
                        }
                    } else if property == "color" {
                        properties.insert("color".into(), parse_color(value));
                    } else if property.contains("background") {
                        properties.insert("background-color".into(), parse_color(value));
                    } else if property == "padding" {
                        let val = value.trim_end_matches("px").to_string();
                        properties.insert("padding".into(), val);
                    } else if property == "display" {
                        properties.insert("display".into(), value.to_lowercase());
                    } else if property == "width" {
                        properties.insert("width".into(), value.trim_end_matches("px").to_string());
                    } else if property == "height" {
                        properties.insert("height".into(), value.trim_end_matches("px").to_string());
                    }
                }
            }

            for selector in selector_block.split(',').filter(|s| !s.trim().is_empty()) {
                let (tag_name, specificity) = parse_selector(selector);
                if !properties.is_empty() {
                    rules.push((specificity, selector.trim().to_string(), properties.clone()));
                }
            }
        }
    }
    rules
}

fn apply_inline_styles(node: &Node) -> HashMap<String, String> {
    let mut inline_props = HashMap::new();
    
    if let Some(inline) = node.attributes.get("style") {
        for decl in inline.split(';') {
            if let Some((prop, val)) = decl.split_once(':') {
                let property = prop.trim().to_lowercase();
                let value = val.trim();
                
                if property == "color" {
                    inline_props.insert("color".into(), parse_color(value));
                } else if property.contains("background") {
                    inline_props.insert("background-color".into(), parse_color(value));
                } else if property == "font-size" {
                    if value.ends_with("px") {
                        inline_props.insert("size".into(), value.trim_end_matches("px").to_string());
                    }
                } else if property == "padding" {
                    inline_props.insert("padding".into(), value.trim_end_matches("px").to_string());
                }
            }
        }
    }
    
    inline_props
}

pub fn compute(root: &Node) -> TagStyles {
    let mut final_styles: TagStyles = HashMap::new();

    // Default styles
    let mut default_rule = HashMap::new();
    default_rule.insert("size".into(), "24.0".into());
    default_rule.insert("color".into(), "0, 0, 0".into());
    default_rule.insert("background-color".into(), "255, 255, 255".into());
    default_rule.insert("display".into(), "block".into());
    default_rule.insert("padding".into(), "0".into());

    final_styles.insert("default".into(), default_rule.clone());
    final_styles.insert("root".into(), default_rule.clone());

    // HTML element defaults
    let mut h1_rule = HashMap::new();
    h1_rule.insert("size".into(), "48.0".into());
    h1_rule.insert("padding".into(), "10".into());
    final_styles.insert("h1".into(), h1_rule);

    let mut h2_rule = HashMap::new();
    h2_rule.insert("size".into(), "36.0".into());
    h2_rule.insert("padding".into(), "8".into());
    final_styles.insert("h2".into(), h2_rule);

    let mut h3_rule = HashMap::new();
    h3_rule.insert("size".into(), "30.0".into());
    h3_rule.insert("padding".into(), "6".into());
    final_styles.insert("h3".into(), h3_rule);

    let mut p_rule = HashMap::new();
    p_rule.insert("padding".into(), "8".into());
    final_styles.insert("p".into(), p_rule);

    let mut div_rule = HashMap::new();
    div_rule.insert("display".into(), "block".into());
    final_styles.insert("div".into(), div_rule);

    let mut a_rule = HashMap::new();
    a_rule.insert("color".into(), "0, 0, 255".into()); // Blue
    final_styles.insert("a".into(), a_rule);

    // Collect CSS rules from <style> tags
    let mut css_rules: Vec<Rule> = vec![];
    let mut queue: Vec<Node> = vec![root.clone()];

    while let Some(node) = queue.pop() {
        if node.name == "style" {
            if let Some(css_node) = node.children.iter().find(|c| c.name == "text") {
                css_rules.extend(parse_css(&css_node.value));
            }
        }
        for child in node.children.clone() {
            queue.push(child);
        }
    }

    // Sort by specificity (lowest to highest)
    css_rules.sort_by(|a, b| a.0.cmp(&b.0));

    // Apply CSS rules
    for (_, selector, properties) in css_rules {
        let (tag_name, _) = parse_selector(&selector);
        let entry = final_styles.entry(tag_name).or_insert_with(HashMap::new);
        merge_rules(entry, properties);
    }

    final_styles
}