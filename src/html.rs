#[derive(Clone)]
pub struct Token {
    pub kind: String,
    pub value: String,
}

pub fn tokenize(input: &str) -> Vec<Token> {
    let mut list: Vec<Token> = vec![];
    let mut buffer = String::new();
    let mut in_tag = false;

    for c in input.chars() {
        if c == '<' {
            // push collected text
            if !buffer.trim().is_empty() && !in_tag {
                list.push(Token {
                    kind: "text".into(),
                    value: buffer.trim().into(),
                });
            }
            buffer.clear();
            in_tag = true;
        } else if c == '>' {
            // end of tag, push the tag content
            let s = buffer.trim().to_string();
            if !s.is_empty() {
                list.push(Token {
                    kind: "tag".into(),
                    value: s,
                });
            }
            buffer.clear();
            in_tag = false;
        } else {
            buffer.push(c);
        }
    }

    if !buffer.trim().is_empty() && !in_tag {
        list.push(Token {
            kind: "text".into(),
            value: buffer.trim().into(),
        });
    }

    list
}