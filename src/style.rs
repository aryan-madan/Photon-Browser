use crate::document::Node;
use std::collections::HashMap;

pub fn compute(root: &Node) -> HashMap<String, HashMap<String, String>> {
    let mut map: HashMap<String, HashMap<String, String>> = HashMap::new();
    let mut queue: Vec<Node> = vec![root.clone()];

    while let Some(node) = queue.pop() {
        if node.name == "h1" {
            let mut rule = HashMap::new();
            rule.insert("size".into(), "36".into());
            map.insert(node.name.clone(), rule);
        } else if node.name == "title" {
            let mut rule = HashMap::new();
            rule.insert("size".into(), "24".into());
            map.insert(node.name.clone(), rule);
        } else if node.name == "p" {
            let mut rule = HashMap::new();
            rule.insert("size".into(), "18".into());
            map.insert(node.name.clone(), rule);
        }
        for child in node.children.clone() {
            queue.push(child);
        }
    }

    map
}
