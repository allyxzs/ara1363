//! Minimal JSON reader for {"ingredients":[...]} — stdlib only.

pub fn parse_ingredients(raw: &str) -> Result<Vec<String>, String> {
    let key = raw.find("\"ingredients\"").ok_or("missing \"ingredients\" array")?;
    let rest = &raw[key..];
    let open = rest.find('[').ok_or("ingredients must be an array")?;
    let close = rest.rfind(']').ok_or("ingredients array not closed")?;
    if close < open { return Err("ingredients array malformed".into()); }
    let inner = &rest[open + 1..close];
    let mut out = Vec::new();
    let mut chars = inner.chars().peekable();
    loop {
        match chars.next() {
            None => break,
            Some('"') => {
                let mut s = String::new();
                let mut closed = false;
                while let Some(c) = chars.next() {
                    match c {
                        '\\' => match chars.next() {
                            Some('n') => s.push('\n'),
                            Some('t') => s.push('\t'),
                            Some('r') => s.push('\r'),
                            Some('u') => {
                                let hex: String = chars.by_ref().take(4).collect();
                                if let Ok(n) = u32::from_str_radix(&hex, 16) {
                                    if let Some(ch) = char::from_u32(n) { s.push(ch); }
                                }
                            }
                            Some(other) => s.push(other),
                            None => return Err("unterminated escape".into()),
                        },
                        '"' => { closed = true; break; }
                        c => s.push(c),
                    }
                }
                if !closed { return Err("unterminated string".into()); }
                if !s.trim().is_empty() { out.push(s); }
            }
            Some(c) if c.is_whitespace() || c == ',' => {}
            Some(_) => return Err("ingredients must be strings".into()),
        }
    }
    if out.is_empty() { return Err("ingredients must not be empty".into()); }
    Ok(out)
}
