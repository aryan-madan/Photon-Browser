use crate::document::Node;
use std::collections::HashMap;

pub fn compute(root: &Node) -> HashMap<String, HashMap<String, String>> {
    let mut map: HashMap<String, HashMap<String, String>> = HashMap::new();
    let mut queue: Vec<Node> = vec![root.clone()];

    let mut default_rule = HashMap::new();
    default_rule.insert("size".into(), "16.0".into());
    default_rule.insert("color".into(), "0, 0, 0".into());
    map.insert("default".into(), default_rule.clone());
    map.insert("root".into(), default_rule);


    while let Some(node) = queue.pop() {
        if node.name == "h1" {
            let mut rule = HashMap::new();
            rule.insert("size".into(), "36.0".into());
            rule.insert("color".into(), "255, 0, 0".into());
            map.insert(node.name.clone(), rule);
        } else if node.name == "h2" {
            let mut rule = HashMap::new();
            rule.insert("size".into(), "30.0".into());
            rule.insert("color".into(), "0, 0, 255".into());
            map.insert(node.name.clone(), rule);
        } else if node.name == "h3" {
            let mut rule = HashMap::new();
            rule.insert("size".into(), "24.0".into());
            rule.insert("color".into(), "128, 0, 128".into());
            map.insert(node.name.clone(), rule);
        } else if node.name == "title" {
            let mut rule = HashMap::new();
            rule.insert("size".into(), "24.0".into());
            rule.insert("color".into(), "0, 128, 0".into());
            map.insert(node.name.clone(), rule);
        } else if node.name == "p" {
            let mut rule = HashMap::new();
            rule.insert("size".into(), "18.0".into());
            rule.insert("color".into(), "0, 0, 0".into());
            map.insert(node.name.clone(), rule);
        }
        for child in node.children.clone() {
            queue.push(child);
        }
    }

    map
}