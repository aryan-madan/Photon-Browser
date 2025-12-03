use crate::html::Token;

#[derive(Clone)]
pub struct Node {
    pub name: String,
    pub value: String,
    pub children: Vec<Node>,
}

pub fn build(tokens: Vec<Token>) -> Node {
    let mut stack: Vec<Node> = vec![];
    let root = Node { name: "root".into(), value: "".into(), children: vec![] };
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
            } else {
                let name = raw.split_whitespace().next().unwrap_or("div").to_string();
                let node = Node { name, value: "".into(), children: vec![] };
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

    stack.remove(0)
}
