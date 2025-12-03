use crate::html::Token;

#[derive(Clone)]
pub struct Node {
    pub name: String,
    pub value: String,
    pub children: Vec<Node>,
}

pub fn build(tokens: Vec<Token>) -> Node {
    let mut stack: Vec<Node> = vec![];
    let initial_root = Node { name: "root".into(), value: "".into(), children: vec![] };
    stack.push(initial_root.clone());

    for token in tokens.into_iter() {
        if token.kind == "tag" {
            let raw = token.value;
            
            let tag_name = raw.split_whitespace().next().unwrap_or("").to_string();

            if raw.starts_with('/') {
                let expected_name = raw.trim_start_matches('/').split_whitespace().next().unwrap_or("");
                
                let mut closed_node: Option<Node> = None;
                while let Some(top) = stack.pop() {
                    if top.name == expected_name {
                        closed_node = Some(top);
                        break;
                    }
                    if stack.len() > 0 {
                        stack.last_mut().unwrap().children.push(top);
                    }
                }

                if let Some(node) = closed_node {
                    if let Some(parent) = stack.last_mut() {
                        parent.children.push(node);
                    }
                }
            } else {
                let node = Node { name: tag_name, value: "".into(), children: vec![] };
                stack.push(node);
            }
        } else {
            if let Some(top) = stack.last_mut() {
                top.children.push(Node { name: "text".into(), value: token.value.clone(), children: vec![] });
            }
        }
    }

    while stack.len() > 1 {
        let node = stack.pop().unwrap();
        if let Some(parent) = stack.last_mut() {
            parent.children.push(node);
        }
    }

    if stack.len() == 1 {
        stack.remove(0)
    } else {
        initial_root
    }
}