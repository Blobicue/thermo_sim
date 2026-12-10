//! Zero-Dependency Hardened JSON Escaping & Parsing Utilities (`json_util`)
//!
//! Keeps the entire `thermo_sim` workspace strictly zero-dependency while properly handling
//! RFC 8259 string escaping (`\"`, `\\`, `\n`, `\r`, `\t`, control characters) and
//! quote-aware string field extraction.

/// Escape a Rust string slice for safe embedding inside a JSON string literal (without outer quotes).
pub fn escape_json_string(input: &str) -> String {
    let mut out = String::with_capacity(input.len() + 8);
    for ch in input.chars() {
        match ch {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            '\u{08}' => out.push_str("\\b"),
            '\u{0C}' => out.push_str("\\f"),
            c if (c as u32) < 0x20 => {
                out.push_str(&format!("\\u{:04x}", c as u32));
            }
            c => out.push(c),
        }
    }
    out
}

/// Unescape a JSON string body (without outer quotes) according to RFC 8259.
pub fn unescape_json_string(input: &str) -> Result<String, String> {
    let mut out = String::with_capacity(input.len());
    let mut chars = input.chars().peekable();
    while let Some(ch) = chars.next() {
        if ch != '\\' {
            out.push(ch);
            continue;
        }
        let esc = chars
            .next()
            .ok_or_else(|| "Truncated escape sequence at end of JSON string".to_string())?;
        match esc {
            '"' => out.push('"'),
            '\\' => out.push('\\'),
            '/' => out.push('/'),
            'b' => out.push('\u{08}'),
            'f' => out.push('\u{0C}'),
            'n' => out.push('\n'),
            'r' => out.push('\r'),
            't' => out.push('\t'),
            'u' => {
                let mut hex = String::with_capacity(4);
                for _ in 0..4 {
                    let h = chars
                        .next()
                        .ok_or_else(|| "Truncated \\uXXXX escape in JSON string".to_string())?;
                    hex.push(h);
                }
                let code = u32::from_str_radix(&hex, 16)
                    .map_err(|_| format!("Invalid hex in \\u{} escape", hex))?;
                let decoded = char::from_u32(code)
                    .ok_or_else(|| format!("Invalid Unicode scalar \\u{}", hex))?;
                out.push(decoded);
            }
            other => return Err(format!("Unsupported JSON escape sequence \\{}", other)),
        }
    }
    Ok(out)
}

/// Extract a JSON string value for a given object key, respecting escaped quotes and whitespace.
pub fn extract_json_string(json: &str, key: &str) -> Option<String> {
    let needle = format!("\"{}\"", escape_json_string(key));
    let mut search_start = 0;
    while let Some(rel_pos) = json[search_start..].find(&needle) {
        let key_end = search_start + rel_pos + needle.len();
        let after_key = json[key_end..].trim_start();
        if let Some(after_colon) = after_key.strip_prefix(':') {
            let after_ws = after_colon.trim_start();
            if let Some(rest) = after_ws.strip_prefix('"') {
                // Scan until unescaped closing quote
                let mut escaped = false;
                let mut end_idx = None;
                for (i, ch) in rest.char_indices() {
                    if escaped {
                        escaped = false;
                    } else if ch == '\\' {
                        escaped = true;
                    } else if ch == '"' {
                        end_idx = Some(i);
                        break;
                    }
                }
                if let Some(end) = end_idx {
                    return unescape_json_string(&rest[..end]).ok();
                }
            }
        }
        search_start = key_end;
    }
    None
}

/// Extract a JSON numeric value (`f64`) for a given object key, respecting whitespace around `:`.
pub fn extract_json_number(json: &str, key: &str) -> Option<f64> {
    let needle = format!("\"{}\"", escape_json_string(key));
    let mut search_start = 0;
    while let Some(rel_pos) = json[search_start..].find(&needle) {
        let key_end = search_start + rel_pos + needle.len();
        let after_key = json[key_end..].trim_start();
        if let Some(after_colon) = after_key.strip_prefix(':') {
            let after_ws = after_colon.trim_start();
            let end = after_ws
                .find(|c: char| {
                    !(c.is_ascii_digit()
                        || c == '-'
                        || c == '+'
                        || c == '.'
                        || c == 'e'
                        || c == 'E')
                })
                .unwrap_or(after_ws.len());
            if end > 0
                && let Ok(val) = after_ws[..end].parse::<f64>()
            {
                return Some(val);
            }
        }
        search_start = key_end;
    }
    None
}

/// Extract a JSON boolean value for a given object key.
pub fn extract_json_bool(json: &str, key: &str) -> Option<bool> {
    let needle = format!("\"{}\"", escape_json_string(key));
    let mut search_start = 0;
    while let Some(rel_pos) = json[search_start..].find(&needle) {
        let key_end = search_start + rel_pos + needle.len();
        let after_key = json[key_end..].trim_start();
        if let Some(after_colon) = after_key.strip_prefix(':') {
            let after_ws = after_colon.trim_start();
            if after_ws.starts_with("true") {
                return Some(true);
            } else if after_ws.starts_with("false") {
                return Some(false);
            }
        }
        search_start = key_end;
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_json_escape_unescape_round_trip() {
        let samples = [
            "simple text",
            "quotes \"inside\" and \\backslashes\\",
            "line1\nline2\r\n\ttabbed",
            "control\u{0001}\u{0008}\u{000C}\u{001F}end",
            "unicode: ΔS = 0 J/K, π/8, λx.x",
        ];
        for s in samples {
            let escaped = escape_json_string(s);
            assert!(
                !escaped.contains('\n') && !escaped.contains('\r'),
                "escaped string must not contain raw newlines"
            );
            let round_tripped = unescape_json_string(&escaped).expect("valid escape");
            assert_eq!(round_tripped, s);
        }
    }

    #[test]
    fn test_json_extract_fields_with_escaped_quotes_and_scientific_numbers() {
        let desc = "A \"quoted\" path: C:\\dir\\file\nline2";
        let payload = format!(
            "{{\n  \"id\": \"p_01\",\n  \"description\": \"{}\",\n  \"cycles\": 42,\n  \"energy\": 1.25e-12,\n  \"proven\": true\n}}",
            escape_json_string(desc)
        );
        assert_eq!(extract_json_string(&payload, "id").as_deref(), Some("p_01"));
        assert_eq!(
            extract_json_string(&payload, "description").as_deref(),
            Some(desc)
        );
        assert_eq!(extract_json_number(&payload, "cycles"), Some(42.0));
        assert!((extract_json_number(&payload, "energy").unwrap() - 1.25e-12).abs() < 1e-24);
        assert_eq!(extract_json_bool(&payload, "proven"), Some(true));
    }

    #[test]
    fn test_json_unescape_rejects_invalid_escape() {
        assert!(unescape_json_string("bad\\xescape").is_err());
        assert!(unescape_json_string("truncated\\").is_err());
        assert!(unescape_json_string("short\\u12").is_err());
    }
}
