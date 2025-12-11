use crate::html::Token;
use std::collections::HashMap;
use lazy_static::lazy_static;
use regex::Regex;

#[derive(Clone, Debug)]
pub struct Node {
    pub name: String,
    pub value: String,
    pub attributes: HashMap<String, String>,
    pub children: Vec<Node>,
}

lazy_static! {
    // handles quoted and unquoted attribute values properly
    static ref ATTRIBUTE_REGEX: Regex = Regex::new(
        r#"(\w+)\s*=\s*(?:"([^"]*)"|'([^']*)'|([^\s>]*))"#
    ).unwrap();
}

fn is_self_closing(tag: &str) -> bool {
    matches!(
        tag.to_lowercase().as_str(),
        "img" | "br" | "hr" | "input" | "meta" | "link" | "area" | "base" | "col" | "embed" | "source" | "track" | "wbr"
    )
}

fn parse_attributes(raw_tag: &str) -> HashMap<String, String> {
    let mut attrs = HashMap::new();
    
    if let Some(space_pos) = raw_tag.find(|c: char| c.is_whitespace()) {
        let attr_string = &raw_tag[space_pos..];

        for cap in ATTRIBUTE_REGEX.captures_iter(attr_string) {
            let key = cap[1].to_string();
            let value = cap.get(2)
                .or(cap.get(3))
                .or(cap.get(4))
                .map(|m| m.as_str().to_string())
                .unwrap_or_default();
            attrs.insert(key, value);
        }
    }
    attrs
}

pub fn build(tokens: Vec<Token>) -> Node {
    let mut stack: Vec<Node> = vec![];
    let root = Node {
        name: "root".into(),
        value: "".into(),
        attributes: HashMap::new(),
        children: vec![],
    };
    stack.push(root);

    for token in tokens.into_iter() {
        if token.kind == "tag" {
            let raw = token.value;
            
            if raw.starts_with('/') {
                if stack.len() > 1 {
                    let node = stack.pop().unwrap();
                    if let Some(parent) = stack.last_mut() {
                        parent.children.push(node);
                    }
                }
            } else if raw.ends_with('/') || raw.starts_with('!') {
                if raw.starts_with('!') {
                    continue;
                }
                
                let clean = raw.trim_end_matches('/').trim();
                let name = clean.split_whitespace().next().unwrap_or("div").to_string();
                
                // check if this is a naturally self-closing tag
                if is_self_closing(&name) || raw.ends_with('/') {
                    let attributes = parse_attributes(clean);
                    let node = Node {
                        name,
                        value: "".into(),
                        attributes,
                        children: vec![],
                    };
                    if let Some(parent) = stack.last_mut() {
                        parent.children.push(node);
                    }
                } else {
                    let attributes = parse_attributes(clean);
                    let node = Node {
                        name,
                        value: "".into(),
                        attributes,
                        children: vec![],
                    };
                    stack.push(node);
                }
            } else {
                let name = raw.split_whitespace().next().unwrap_or("div").to_string();
                
                if is_self_closing(&name) {
                    let attributes = parse_attributes(&raw);
                    let node = Node {
                        name,
                        value: "".into(),
                        attributes,
                        children: vec![],
                    };
                    if let Some(parent) = stack.last_mut() {
                        parent.children.push(node);
                    }
                } else {
                    let attributes = parse_attributes(&raw);
                    let node = Node {
                        name,
                        value: "".into(),
                        attributes,
                        children: vec![],
                    };
                    stack.push(node);
                }
            }
        } else {
            // text node
            if let Some(top) = stack.last_mut() {
                let trimmed = token.value.trim();
                if !trimmed.is_empty() {
                    top.children.push(Node {
                        name: "text".into(),
                        value: token.value.clone(),
                        attributes: HashMap::new(),
                        children: vec![],
                    });
                }
            }
        }
    }

    // stack unwinding - close any unclosed tags
    while stack.len() > 1 {
        let node = stack.pop().unwrap();
        if let Some(parent) = stack.last_mut() {
            parent.children.push(node);
        }
    }

    stack.remove(0)
}