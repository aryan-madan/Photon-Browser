#[derive(Clone)]
pub struct Token {
    pub kind: String,
    pub value: String,
}

pub fn tokenize(input: &str) -> Vec<Token> {
    let mut list: Vec<Token> = vec![];
    let mut buffer = String::new();
    let mut in_tag = false;
    let mut skip_content = false; 

    for c in input.chars() {
        if c == '<' {
            if !skip_content {
                if !buffer.trim().is_empty() && !in_tag {
                    list.push(Token { kind: "text".into(), value: buffer.trim().into() });
                }
            }
            buffer.clear();
            in_tag = true;
        } else if c == '>' {
            let s = buffer.trim().to_string();
            
            if !s.is_empty() {
                if s.starts_with("script") || s.starts_with("style") {
                    skip_content = true;
                } else if s.starts_with("/script") || s.starts_with("/style") {
                    skip_content = false;
                }
                
                if !skip_content || s.starts_with('/') {
                    list.push(Token { kind: "tag".into(), value: s });
                }
            }
            
            buffer.clear();
            in_tag = false;
        } else {
            buffer.push(c);
        }
    }

    if !buffer.trim().is_empty() && !in_tag && !skip_content {
        list.push(Token { kind: "text".into(), value: buffer.trim().into() });
    }

    list
}