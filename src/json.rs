//! Minimal JSON helpers (no external crates).
use crate::nucleo::{Item, Summary, AGENTE, FIELD_A, FIELD_B, FIELD_C, PORTA};

pub fn escape(s: &str) -> String {
    s.replace('\\', "\\\\").replace('"', "\\\"")
}

fn field_str(obj: &str, key: &str) -> Option<String> {
    let pat = format!("\"{}\"", key);
    let i = obj.find(&pat)? + pat.len();
    let rest = obj[i..].trim_start().strip_prefix(':')?.trim_start();
    let rest = rest.strip_prefix('"')?;
    let end = rest.find('"')?;
    Some(rest[..end].to_string())
}

fn field_num(obj: &str, key: &str) -> Option<f64> {
    let pat = format!("\"{}\"", key);
    let i = obj.find(&pat)? + pat.len();
    let rest = obj[i..].trim_start().strip_prefix(':')?.trim_start();
    let mut end = 0;
    for (j, c) in rest.char_indices() {
        if c.is_ascii_digit() || c == '.' || c == '-' || c == 'e' || c == 'E' || c == '+' {
            end = j + c.len_utf8();
        } else {
            break;
        }
    }
    rest[..end].parse().ok()
}

/// Parse {"items":[{...}, ...]} (also accepts a bare array).
pub fn parse_items(input: &str) -> Result<Vec<Item>, String> {
    let mut out = Vec::new();
    let mut depth = 0i32;
    let mut start: Option<usize> = None;
    for (i, c) in input.char_indices() {
        match c {
            '{' => {
                if depth == 1 {
                    start = Some(i);
                }
                depth += 1;
            }
            '}' => {
                depth -= 1;
                if depth == 1 {
                    if let Some(s) = start.take() {
                        let obj = &input[s..=i];
                        if let Some(name) = field_str(obj, "name") {
                            out.push(Item {
                                name,
                                a: field_num(obj, FIELD_A).ok_or("missing field a")?,
                                b: field_num(obj, FIELD_B).ok_or("missing field b")?,
                                c: field_num(obj, FIELD_C).ok_or("missing field c")?,
                            });
                        }
                    }
                }
            }
            _ => {}
        }
    }
    if out.is_empty() {
        return Err("no items found".into());
    }
    Ok(out)
}

pub fn summary_json(s: &Summary) -> String {
    let mut out = format!(
        "{{\"agente\":\"{}\",\"porta\":{},\"items\":[",
        AGENTE, PORTA
    );
    for (i, r) in s.items.iter().enumerate() {
        if i > 0 {
            out.push(',');
        }
        out.push_str(&format!(
            "{{\"name\":\"{}\",\"{}\":{},\"{}\":{},\"{}\":{},\"score\":{:.1},\"band\":\"{}\"}}",
            escape(&r.name), FIELD_A, r.a, FIELD_B, r.b, FIELD_C, r.c, r.score, r.band
        ));
    }
    out.push_str(&format!(
        "],\"average\":{:.1},\"top\":\"{}\",\"count\":{}}}",
        s.average,
        escape(&s.top),
        s.items.len()
    ));
    out
}
