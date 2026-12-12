//! Zero-Dependency SystemVerilog-to-Verilog-2001 Pre-Lowering Pass (`v4.1.0`).
//!
//! Enables `thermo probe-verify` and `thermo probe-fix` (CLI + `wasm32-unknown-unknown`) to ingest
//! modern synthesizable SystemVerilog (`.sv`) directly without requiring external synthesis tools:
//! - Module `#(parameter ...)` & body `parameter` / `localparam` integer constant folding
//! - `typedef enum [logic [K:0]] { ... } t_name;` constant & type lowering
//! - `generate for (genvar i = LO; i < HI; i++) begin [: lbl] ... end [endgenerate]` unrolling
//! - Packed 2D array flattening (`logic [1:0][W-1:0] a` -> `wire [W-1:0] a0, a1` + `a[0][i]` -> `a0[i]`)
//! - `always_ff` -> `always`, `always_comb` -> `assign` (with `if/else` ternary lowering)
//! - `logic` / `bit` -> `reg` (when driven by `<=`) or `wire`, `'0` -> `1'b0`, `'1` -> `1'b1`
//!
//! Pure Verilog-2001 & Liberty gate netlists bypass this pass untouched for zero regression risk.

use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write as _;

/// Fast check: returns `true` only if the input contains SystemVerilog constructs that need lowering.
pub fn contains_systemverilog_syntax(src: &str) -> bool {
    let has_kw = |kw: &str| -> bool {
        let bytes = src.as_bytes();
        let kb = kw.as_bytes();
        let mut i = 0usize;
        while i + kb.len() <= bytes.len() {
            if &bytes[i..i + kb.len()] == kb {
                let left_ok = i == 0
                    || !(bytes[i - 1].is_ascii_alphanumeric()
                        || bytes[i - 1] == b'_'
                        || bytes[i - 1] == b'.');
                let right_ok = i + kb.len() == bytes.len()
                    || !(bytes[i + kb.len()].is_ascii_alphanumeric()
                        || bytes[i + kb.len()] == b'_');
                if left_ok && right_ok {
                    return true;
                }
            }
            i += 1;
        }
        false
    };

    has_kw("logic")
        || has_kw("always_ff")
        || has_kw("always_comb")
        || has_kw("genvar")
        || has_kw("generate")
        || has_kw("localparam")
        || has_kw("parameter")
        || has_kw("typedef")
        || src.contains("][")
        || src.contains("'0")
        || src.contains("'1")
        || src.contains("#(")
}

/// Evaluate a simple constant integer arithmetic expression (`+`, `-`, `*`, `/`, parentheses,
/// decimal/sized literals, and known parameter names).
fn eval_const_int(expr: &str, params: &BTreeMap<String, i64>) -> Option<i64> {
    let tokens = tokenize_int_expr(expr, params)?;
    let mut pos = 0usize;
    let val = parse_int_add(&tokens, &mut pos)?;
    if pos == tokens.len() { Some(val) } else { None }
}

#[derive(Debug, Clone)]
enum IntTok {
    Num(i64),
    Plus,
    Minus,
    Star,
    Slash,
    LParen,
    RParen,
}

fn parse_verilog_int_literal(s: &str) -> Option<i64> {
    let clean = s.replace('_', "");
    if let Some((_, rhs)) = clean.split_once('\'') {
        let mut chars = rhs.chars();
        let base = chars.next()?;
        let digits: String = chars.collect();
        return match base.to_ascii_lowercase() {
            'd' => digits.parse::<i64>().ok(),
            'h' => i64::from_str_radix(&digits, 16).ok(),
            'b' => i64::from_str_radix(&digits, 2).ok(),
            'o' => i64::from_str_radix(&digits, 8).ok(),
            _ => None,
        };
    }
    clean.parse::<i64>().ok()
}

fn tokenize_int_expr(expr: &str, params: &BTreeMap<String, i64>) -> Option<Vec<IntTok>> {
    let mut out = Vec::new();
    let bytes = expr.as_bytes();
    let mut i = 0usize;
    while i < bytes.len() {
        let ch = bytes[i];
        if ch.is_ascii_whitespace() {
            i += 1;
            continue;
        }
        match ch {
            b'+' => {
                out.push(IntTok::Plus);
                i += 1;
            }
            b'-' => {
                out.push(IntTok::Minus);
                i += 1;
            }
            b'*' => {
                out.push(IntTok::Star);
                i += 1;
            }
            b'/' => {
                out.push(IntTok::Slash);
                i += 1;
            }
            b'(' => {
                out.push(IntTok::LParen);
                i += 1;
            }
            b')' => {
                out.push(IntTok::RParen);
                i += 1;
            }
            c if c.is_ascii_digit() => {
                let start = i;
                while i < bytes.len()
                    && (bytes[i].is_ascii_alphanumeric() || bytes[i] == b'\'' || bytes[i] == b'_')
                {
                    i += 1;
                }
                let v = parse_verilog_int_literal(&expr[start..i])?;
                out.push(IntTok::Num(v));
            }
            c if c.is_ascii_alphabetic() || c == b'_' => {
                let start = i;
                while i < bytes.len() && (bytes[i].is_ascii_alphanumeric() || bytes[i] == b'_') {
                    i += 1;
                }
                let name = &expr[start..i];
                let &v = params.get(name)?;
                out.push(IntTok::Num(v));
            }
            _ => return None,
        }
    }
    Some(out)
}

fn parse_int_add(toks: &[IntTok], pos: &mut usize) -> Option<i64> {
    let mut lhs = parse_int_mul(toks, pos)?;
    while *pos < toks.len() {
        match toks[*pos] {
            IntTok::Plus => {
                *pos += 1;
                lhs += parse_int_mul(toks, pos)?;
            }
            IntTok::Minus => {
                *pos += 1;
                lhs -= parse_int_mul(toks, pos)?;
            }
            _ => break,
        }
    }
    Some(lhs)
}

fn parse_int_mul(toks: &[IntTok], pos: &mut usize) -> Option<i64> {
    let mut lhs = parse_int_atom(toks, pos)?;
    while *pos < toks.len() {
        match toks[*pos] {
            IntTok::Star => {
                *pos += 1;
                lhs *= parse_int_atom(toks, pos)?;
            }
            IntTok::Slash => {
                *pos += 1;
                let rhs = parse_int_atom(toks, pos)?;
                if rhs == 0 {
                    return None;
                }
                lhs /= rhs;
            }
            _ => break,
        }
    }
    Some(lhs)
}

fn parse_int_atom(toks: &[IntTok], pos: &mut usize) -> Option<i64> {
    if *pos >= toks.len() {
        return None;
    }
    match toks[*pos] {
        IntTok::Num(v) => {
            *pos += 1;
            Some(v)
        }
        IntTok::Minus => {
            *pos += 1;
            Some(-parse_int_atom(toks, pos)?)
        }
        IntTok::LParen => {
            *pos += 1;
            let v = parse_int_add(toks, pos)?;
            if matches!(toks.get(*pos), Some(IntTok::RParen)) {
                *pos += 1;
                Some(v)
            } else {
                None
            }
        }
        _ => None,
    }
}

/// Replace whole-word identifier occurrences using `map`, leaving `.PIN` port labels and literals intact.
fn replace_identifiers(src: &str, map: &BTreeMap<String, String>) -> String {
    if map.is_empty() {
        return src.to_string();
    }
    let mut out = String::with_capacity(src.len() + 64);
    let bytes = src.as_bytes();
    let mut i = 0usize;
    while i < bytes.len() {
        let ch = bytes[i];
        // Leave `.PIN` port names untouched
        if ch == b'.'
            && i + 1 < bytes.len()
            && (bytes[i + 1].is_ascii_alphabetic() || bytes[i + 1] == b'_')
        {
            out.push('.');
            i += 1;
            while i < bytes.len() && (bytes[i].is_ascii_alphanumeric() || bytes[i] == b'_') {
                out.push(bytes[i] as char);
                i += 1;
            }
            continue;
        }
        // Leave numeric literals like `4'b0` untouched
        if ch.is_ascii_digit() {
            while i < bytes.len()
                && (bytes[i].is_ascii_alphanumeric() || bytes[i] == b'\'' || bytes[i] == b'_')
            {
                out.push(bytes[i] as char);
                i += 1;
            }
            continue;
        }
        if ch.is_ascii_alphabetic() || ch == b'_' {
            let start = i;
            while i < bytes.len() && (bytes[i].is_ascii_alphanumeric() || bytes[i] == b'_') {
                i += 1;
            }
            let tok = &src[start..i];
            if let Some(repl) = map.get(tok) {
                out.push_str(repl);
            } else {
                out.push_str(tok);
            }
            continue;
        }
        out.push(ch as char);
        i += 1;
    }
    out
}

/// Fold constant bracket slices `[W-1:0]` -> `[3:0]` and `[i+1]` -> `[2]`.
fn fold_bracket_const_exprs(src: &str, params: &BTreeMap<String, i64>) -> String {
    let mut out = String::with_capacity(src.len());
    let bytes = src.as_bytes();
    let mut i = 0usize;
    while i < bytes.len() {
        if bytes[i] == b'[' {
            let mut j = i + 1;
            let mut depth = 1usize;
            while j < bytes.len() && depth > 0 {
                if bytes[j] == b'[' {
                    depth += 1;
                } else if bytes[j] == b']' {
                    depth -= 1;
                }
                j += 1;
            }
            if depth == 0 {
                let inner = &src[i + 1..j - 1];
                if let Some((a, b)) = inner.split_once(':') {
                    let fa = eval_const_int(a, params)
                        .map(|v| v.to_string())
                        .unwrap_or_else(|| a.trim().to_string());
                    let fb = eval_const_int(b, params)
                        .map(|v| v.to_string())
                        .unwrap_or_else(|| b.trim().to_string());
                    let _ = write!(out, "[{fa}:{fb}]");
                } else if let Some(v) = eval_const_int(inner, params) {
                    let _ = write!(out, "[{v}]");
                } else {
                    out.push_str(&src[i..j]);
                }
                i = j;
                continue;
            }
        }
        out.push(bytes[i] as char);
        i += 1;
    }
    out
}

/// Extract `#(parameter ...)` module parameter headers, body `parameter`/`localparam` statements,
/// and `typedef enum` declarations, returning cleaned source + resolved parameter table + enum types.
fn extract_params_and_enums(
    src: &str,
) -> (String, BTreeMap<String, i64>, BTreeMap<String, String>) {
    let mut params: BTreeMap<String, i64> = BTreeMap::new();
    let mut enum_types: BTreeMap<String, String> = BTreeMap::new();
    let mut work = src.to_string();

    // 1. Extract `#(...)` module parameter lists and strip them
    let mut stripped = String::with_capacity(work.len());
    let bytes = work.as_bytes();
    let mut i = 0usize;
    while i < bytes.len() {
        if bytes[i] == b'#' {
            let mut k = i + 1;
            while k < bytes.len() && bytes[k].is_ascii_whitespace() {
                k += 1;
            }
            if k < bytes.len() && bytes[k] == b'(' {
                let mut depth = 1usize;
                let mut j = k + 1;
                while j < bytes.len() && depth > 0 {
                    if bytes[j] == b'(' {
                        depth += 1;
                    } else if bytes[j] == b')' {
                        depth -= 1;
                    }
                    j += 1;
                }
                if depth == 0 {
                    let plist = &work[k + 1..j - 1];
                    for entry in plist.split(',') {
                        if let Some((lhs, rhs)) = entry.split_once('=') {
                            let name = lhs.split_whitespace().last().unwrap_or("").trim();
                            if !name.is_empty()
                                && let Some(v) = eval_const_int(rhs, &params)
                            {
                                params.insert(name.to_string(), v);
                            }
                        }
                    }
                    i = j;
                    continue;
                }
            }
        }
        stripped.push(bytes[i] as char);
        i += 1;
    }
    work = stripped;

    // 2. Extract `typedef enum [logic [MSB:LSB]] { ... } type_name;`
    let mut after_enums = String::with_capacity(work.len());
    let mut pos = 0usize;
    while let Some(rel) = work[pos..].find("typedef") {
        let start = pos + rel;
        after_enums.push_str(&work[pos..start]);
        let Some(semi_rel) = work[start..].find(';') else {
            after_enums.push_str(&work[start..]);
            pos = work.len();
            break;
        };
        let stmt = &work[start..start + semi_rel];
        if stmt.contains("enum")
            && let Some(lb) = stmt.find('{')
            && let Some(rb) = stmt.find('}')
            && rb > lb
        {
            let before_brace = &stmt[..lb];
            let width_str = if let Some(sb) = before_brace.find('[')
                && let Some(eb) = before_brace.find(']')
                && eb > sb
            {
                before_brace[sb..=eb].to_string()
            } else {
                "[1:0]".to_string()
            };
            let tname = stmt[rb + 1..].trim();
            if !tname.is_empty() {
                enum_types.insert(tname.to_string(), width_str);
            }
            let mut next_val = 0i64;
            for item in stmt[lb + 1..rb].split(',') {
                let it = item.trim();
                if it.is_empty() {
                    continue;
                }
                if let Some((k, v)) = it.split_once('=') {
                    let v_eval = eval_const_int(v, &params).unwrap_or(next_val);
                    params.insert(k.trim().to_string(), v_eval);
                    next_val = v_eval + 1;
                } else {
                    params.insert(it.to_string(), next_val);
                    next_val += 1;
                }
            }
        }
        pos = start + semi_rel + 1;
    }
    after_enums.push_str(&work[pos..]);
    work = after_enums;

    // 3. Extract body `parameter` / `localparam` statements and remove them
    let mut out = String::with_capacity(work.len());
    for line in work.lines() {
        let t = line.trim();
        let is_param_line = t.starts_with("localparam ")
            || t.starts_with("localparam\t")
            || t.starts_with("parameter ")
            || t.starts_with("parameter\t");
        if is_param_line && t.ends_with(';') {
            let body = t.trim_end_matches(';');
            for entry in body.split(',') {
                if let Some((lhs, rhs)) = entry.split_once('=') {
                    let name = lhs.split_whitespace().last().unwrap_or("").trim();
                    if !name.is_empty()
                        && let Some(v) = eval_const_int(rhs, &params)
                    {
                        params.insert(name.to_string(), v);
                    }
                }
            }
            continue;
        }
        out.push_str(line);
        out.push('\n');
    }

    (out, params, enum_types)
}

/// Find the matching `end` keyword index for a `begin` starting at `start_idx` in `src`.
fn find_matching_end(src: &str, after_begin: usize) -> Option<(usize, usize)> {
    let bytes = src.as_bytes();
    let mut i = after_begin;
    let mut depth = 1usize;
    while i < bytes.len() {
        if bytes[i].is_ascii_alphabetic() || bytes[i] == b'_' {
            let s = i;
            while i < bytes.len() && (bytes[i].is_ascii_alphanumeric() || bytes[i] == b'_') {
                i += 1;
            }
            let tok = &src[s..i];
            if tok == "begin" {
                depth += 1;
            } else if tok == "end" {
                depth -= 1;
                if depth == 0 {
                    return Some((s, i));
                }
            }
        } else {
            i += 1;
        }
    }
    None
}

/// Unroll `for (genvar i = LO; i < HI; i = i + 1)` / `i++` generate loops.
fn unroll_generate_for_loops(src: &str, params: &BTreeMap<String, i64>) -> String {
    let mut work = src.to_string();
    for _pass in 0..8 {
        let Some(for_pos) = find_genvar_for(&work) else {
            break;
        };
        let Some(lp_rel) = work[for_pos..].find('(') else {
            break;
        };
        let lp = for_pos + lp_rel;
        let Some(rp_rel) = work[lp..].find(')') else {
            break;
        };
        let rp = lp + rp_rel;
        let hdr = &work[lp + 1..rp];
        let parts: Vec<&str> = hdr.split(';').collect();
        if parts.len() != 3 {
            break;
        }

        // Parse init: `[genvar] i = 0`
        let Some((lhs_init, rhs_init)) = parts[0].split_once('=') else {
            break;
        };
        let var_name = lhs_init.split_whitespace().last().unwrap_or("").trim();
        let Some(start_val) = eval_const_int(rhs_init, params) else {
            break;
        };

        // Parse condition: `i < W` or `i <= W-1`
        let cond = parts[1].trim();
        let (end_excl, cond_ok) = if let Some((_, rhs)) = cond.split_once("<=") {
            if let Some(v) = eval_const_int(rhs, params) {
                (v + 1, true)
            } else {
                (0, false)
            }
        } else if let Some((_, rhs)) = cond.split_once('<') {
            if let Some(v) = eval_const_int(rhs, params) {
                (v, true)
            } else {
                (0, false)
            }
        } else {
            (0, false)
        };
        if !cond_ok || end_excl < start_val || (end_excl - start_val) > 256 {
            break;
        }

        // Parse step: `i++`, `++i`, `i = i + 1`, `i += 1`
        let step_s = parts[2].trim();
        let step: i64 = if step_s.contains("++") {
            1
        } else if let Some((_, rhs)) = step_s.split_once("+=") {
            eval_const_int(rhs, params).unwrap_or(1).max(1)
        } else if let Some((_, rhs)) = step_s.split_once('+') {
            eval_const_int(rhs, params).unwrap_or(1).max(1)
        } else {
            1
        };

        // Find `begin [: lbl] ... end`
        let tail = &work[rp + 1..];
        let Some(begin_rel) = tail.find("begin") else {
            break;
        };
        let after_begin_kw = rp + 1 + begin_rel + 5;
        let mut body_start = after_begin_kw;
        let mut blk_lbl = "gen".to_string();
        let after_ws = work[after_begin_kw..].trim_start();
        let ws_skip = work[after_begin_kw..].len() - after_ws.len();
        if let Some(rest_colon) = after_ws.strip_prefix(':') {
            let lbl_trim = rest_colon.trim_start();
            let lbl_end = lbl_trim
                .find(|c: char| !(c.is_ascii_alphanumeric() || c == '_'))
                .unwrap_or(lbl_trim.len());
            if lbl_end > 0 {
                blk_lbl = lbl_trim[..lbl_end].to_string();
            }
            let colon_skip = rest_colon.len() - lbl_trim.len();
            body_start = after_begin_kw + ws_skip + 1 + colon_skip + lbl_end;
        }

        let Some((end_start, end_after)) = find_matching_end(&work, body_start) else {
            break;
        };
        let raw_body = &work[body_start..end_start];

        // Collect block-local wire/reg/logic identifiers so each lane gets a unique prefix
        let local_decls = collect_block_local_decls(raw_body);

        let mut unrolled = String::new();
        let mut idx = start_val;
        while idx < end_excl {
            let mut local_params = params.clone();
            local_params.insert(var_name.to_string(), idx);
            let mut id_map = BTreeMap::new();
            id_map.insert(var_name.to_string(), idx.to_string());
            for ld in &local_decls {
                id_map.insert(ld.clone(), format!("{blk_lbl}_{idx}__{ld}"));
            }
            let inst_body = replace_identifiers(raw_body, &id_map);
            let inst_folded = fold_bracket_const_exprs(&inst_body, &local_params);
            unrolled.push_str(&inst_folded);
            unrolled.push('\n');
            idx += step;
        }

        let mut next = String::with_capacity(work.len() + unrolled.len());
        next.push_str(&work[..for_pos]);
        next.push_str(&unrolled);
        next.push_str(&work[end_after..]);
        work = next;
    }

    // Strip `generate`, `endgenerate`, and `genvar ...;` declarations
    let mut cleaned = String::with_capacity(work.len());
    for line in work.lines() {
        let t = line.trim();
        if t == "generate" || t == "endgenerate" || t.starts_with("genvar ") {
            continue;
        }
        cleaned.push_str(line);
        cleaned.push('\n');
    }
    cleaned
}

fn find_genvar_for(src: &str) -> Option<usize> {
    let bytes = src.as_bytes();
    let mut i = 0usize;
    while i + 3 < bytes.len() {
        if &bytes[i..i + 3] == b"for" {
            let left_ok = i == 0 || !(bytes[i - 1].is_ascii_alphanumeric() || bytes[i - 1] == b'_');
            let right_ok = !(bytes[i + 3].is_ascii_alphanumeric() || bytes[i + 3] == b'_');
            if left_ok && right_ok {
                let mut k = i + 3;
                while k < bytes.len() && bytes[k].is_ascii_whitespace() {
                    k += 1;
                }
                if k < bytes.len() && bytes[k] == b'(' {
                    return Some(i);
                }
            }
        }
        i += 1;
    }
    None
}

fn collect_block_local_decls(body: &str) -> BTreeSet<String> {
    let mut locals = BTreeSet::new();
    for stmt in body.split(';') {
        let mut s = stmt.trim();
        let is_decl = s.starts_with("wire ")
            || s.starts_with("reg ")
            || s.starts_with("logic ")
            || s.starts_with("bit ");
        if !is_decl {
            continue;
        }
        // Strip leading type keyword
        if let Some(sp) = s.find(char::is_whitespace) {
            s = s[sp..].trim_start();
        }
        // Strip optional signed/unsigned and packed brackets `[...]`
        for kw in ["signed ", "unsigned "] {
            if let Some(rest) = s.strip_prefix(kw) {
                s = rest.trim_start();
            }
        }
        while s.starts_with('[') {
            if let Some(rb) = s.find(']') {
                s = s[rb + 1..].trim_start();
            } else {
                break;
            }
        }
        for part in s.split(',') {
            let lhs = part.split('=').next().unwrap_or("").trim();
            let name = lhs.split('[').next().unwrap_or("").trim();
            if !name.is_empty() && name.chars().all(|c| c.is_ascii_alphanumeric() || c == '_') {
                locals.insert(name.to_string());
            }
        }
    }
    locals
}

/// Flatten packed 2D array declarations (`[D1_HI:D1_LO][D2_HI:D2_LO] sig`) into 1D vectors
/// (`[D2_HI:D2_LO] sig0, sig1, ...`) and rewrite indexed references `sig[k]` -> `sig{k}`.
fn flatten_packed_2d_arrays(src: &str) -> String {
    let mut array_names: BTreeMap<String, (usize, usize)> = BTreeMap::new();
    let mut out_lines: Vec<String> = Vec::new();

    for line in src.lines() {
        if let Some(expanded) = try_expand_2d_decl_line(line, &mut array_names) {
            out_lines.push(expanded);
        } else {
            out_lines.push(line.to_string());
        }
    }

    let joined = out_lines.join("\n") + "\n";
    if array_names.is_empty() {
        return joined;
    }

    // Rewrite `sig[k]` -> `sig{k}` (and `sig[k][b]` -> `sig{k}[b]`)
    let mut out = String::with_capacity(joined.len());
    let bytes = joined.as_bytes();
    let mut i = 0usize;
    while i < bytes.len() {
        if bytes[i].is_ascii_alphabetic() || bytes[i] == b'_' {
            let start = i;
            while i < bytes.len() && (bytes[i].is_ascii_alphanumeric() || bytes[i] == b'_') {
                i += 1;
            }
            let ident = &joined[start..i];
            if let Some(&(lo, hi)) = array_names.get(ident) {
                let mut k = i;
                while k < bytes.len() && bytes[k].is_ascii_whitespace() {
                    k += 1;
                }
                if k < bytes.len()
                    && bytes[k] == b'['
                    && let Some(rb_rel) = joined[k + 1..].find(']')
                {
                    let idx_str = joined[k + 1..k + 1 + rb_rel].trim();
                    if let Ok(idx_val) = idx_str.parse::<usize>()
                        && idx_val >= lo
                        && idx_val <= hi
                    {
                        let _ = write!(out, "{ident}{idx_val}");
                        i = k + 1 + rb_rel + 1;
                        continue;
                    }
                }
            }
            out.push_str(ident);
            continue;
        }
        out.push(bytes[i] as char);
        i += 1;
    }
    out
}

fn try_expand_2d_decl_line(
    line: &str,
    array_names: &mut BTreeMap<String, (usize, usize)>,
) -> Option<String> {
    let lb1 = line.find('[')?;
    let rb1 = line[lb1 + 1..].find(']')? + lb1 + 1;
    let after1 = line[rb1 + 1..].trim_start();
    if !after1.starts_with('[') {
        return None;
    }
    let rb2_rel = after1[1..].find(']')?;
    let dim1 = &line[lb1 + 1..rb1];
    let dim2 = &after1[1..1 + rb2_rel];
    let (hi1_s, lo1_s) = dim1.split_once(':')?;
    let hi1 = hi1_s.trim().parse::<usize>().ok()?;
    let lo1 = lo1_s.trim().parse::<usize>().ok()?;
    let (lo, hi) = if hi1 >= lo1 { (lo1, hi1) } else { (hi1, lo1) };
    if hi - lo > 16 {
        return None;
    }

    let prefix = line[..lb1].trim_end();
    let rest = after1[1 + rb2_rel + 1..].trim();
    let has_semi = rest.ends_with(';');
    let has_trailing_comma = rest.ends_with(',');
    let body = rest.trim_end_matches(';').trim_end_matches(',').trim();
    if body.is_empty() || body.contains('=') {
        return None;
    }

    let mut expanded_names: Vec<String> = Vec::new();
    for raw_n in body.split(',') {
        let n = raw_n.trim();
        if n.is_empty() || !n.chars().all(|c| c.is_ascii_alphanumeric() || c == '_') {
            return None;
        }
        array_names.insert(n.to_string(), (lo, hi));
        for idx in lo..=hi {
            expanded_names.push(format!("{n}{idx}"));
        }
    }

    if prefix.contains("input") || prefix.contains("output") {
        let mut decls = Vec::new();
        for en in &expanded_names {
            decls.push(format!("{prefix} [{dim2}] {en}"));
        }
        let suffix = if has_semi {
            ";"
        } else if has_trailing_comma {
            ","
        } else {
            ""
        };
        Some(format!("{}{suffix}", decls.join(",\n")))
    } else {
        let suffix = if has_semi { ";" } else { "" };
        Some(format!(
            "{prefix} [{dim2}] {}{suffix}",
            expanded_names.join(", ")
        ))
    }
}

/// Lower `always_comb begin ... end` procedural blocks into continuous `assign` statements.
fn lower_always_comb_blocks(src: &str) -> String {
    let mut work = src.to_string();
    while let Some(ac_pos) = work.find("always_comb") {
        let after_kw = ac_pos + "always_comb".len();
        let tail = work[after_kw..].trim_start();
        let ws = work[after_kw..].len() - tail.len();
        if tail.starts_with("begin") {
            let after_begin = after_kw + ws + 5;
            if let Some((end_start, end_after)) = find_matching_end(&work, after_begin) {
                let body = &work[after_begin..end_start];
                let lowered = lower_comb_statements(body);
                let mut next = String::with_capacity(work.len() + lowered.len());
                next.push_str(&work[..ac_pos]);
                next.push_str(&lowered);
                next.push_str(&work[end_after..]);
                work = next;
                continue;
            }
        } else if let Some(semi_rel) = tail.find(';') {
            let stmt = tail[..semi_rel].trim();
            let lowered = format!("assign {stmt};\n");
            let mut next = String::with_capacity(work.len() + lowered.len());
            next.push_str(&work[..ac_pos]);
            next.push_str(&lowered);
            next.push_str(&work[after_kw + ws + semi_rel + 1..]);
            work = next;
            continue;
        }
        break;
    }
    work
}

fn lower_comb_statements(body: &str) -> String {
    let mut out = String::new();
    let trimmed = body.trim();
    // Handle simple `if (cond) lhs = a; else lhs = b;` inside always_comb
    let mut pos = 0usize;
    let bytes = trimmed.as_bytes();
    while pos < bytes.len() {
        while pos < bytes.len() && bytes[pos].is_ascii_whitespace() {
            pos += 1;
        }
        if pos >= bytes.len() {
            break;
        }
        if trimmed[pos..].starts_with("if")
            && trimmed[pos + 2..].starts_with(|c: char| c.is_ascii_whitespace() || c == '(')
            && let Some(lp_rel) = trimmed[pos..].find('(')
            && let Some(rp_rel) = trimmed[pos + lp_rel..].find(')')
        {
            let cond = trimmed[pos + lp_rel + 1..pos + lp_rel + rp_rel].trim();
            let after_cond = pos + lp_rel + rp_rel + 1;
            if let Some(s1_rel) = trimmed[after_cond..].find(';') {
                let then_stmt = trimmed[after_cond..after_cond + s1_rel].trim();
                let after_then = trimmed[after_cond + s1_rel + 1..].trim_start();
                let ws_el = trimmed[after_cond + s1_rel + 1..].len() - after_then.len();
                if let Some(rest_el) = after_then.strip_prefix("else")
                    && let Some(s2_rel) = rest_el.find(';')
                {
                    let else_stmt = rest_el[..s2_rel].trim();
                    if let (Some((l1, r1)), Some((l2, r2))) =
                        (then_stmt.split_once('='), else_stmt.split_once('='))
                        && l1.trim() == l2.trim()
                    {
                        let _ = writeln!(
                            out,
                            "assign {} = ({cond}) ? ({}) : ({});",
                            l1.trim(),
                            r1.trim(),
                            r2.trim()
                        );
                        pos = after_cond + s1_rel + 1 + ws_el + 4 + s2_rel + 1;
                        continue;
                    }
                }
            }
        }
        if let Some(semi_rel) = trimmed[pos..].find(';') {
            let st = trimmed[pos..pos + semi_rel].trim();
            if !st.is_empty() && st.contains('=') && !st.starts_with("assign ") {
                let _ = writeln!(out, "assign {st};");
            }
            pos += semi_rel + 1;
        } else {
            break;
        }
    }
    out
}

/// Lower synthesizable SystemVerilog source into clean IEEE 1364-2001 Verilog suitable for
/// `flatten_verilog_hierarchy` and `parse_behavioral_verilog`.
pub fn lower_systemverilog_to_verilog2001(clean_src: &str) -> String {
    if !contains_systemverilog_syntax(clean_src) {
        return clean_src.to_string();
    }

    // 1. Extract parameters, localparams & typedef enums
    let (mut work, params, enum_types) = extract_params_and_enums(clean_src);

    // 2. Replace enum type usages with `logic [MSB:LSB]` before folding & 2D flattening
    if !enum_types.is_empty() {
        let mut tmap = BTreeMap::new();
        for (tname, width) in &enum_types {
            tmap.insert(tname.clone(), format!("logic {width}"));
        }
        work = replace_identifiers(&work, &tmap);
    }

    // 3. Substitute constant parameters & enum values, then fold bracket expressions `[W-1:0]`
    let pmap: BTreeMap<String, String> = params
        .iter()
        .map(|(k, v)| (k.clone(), v.to_string()))
        .collect();
    work = replace_identifiers(&work, &pmap);
    work = fold_bracket_const_exprs(&work, &params);

    // 4. Unroll `generate for (genvar i = ...)` blocks
    work = unroll_generate_for_loops(&work, &params);

    // 5. Flatten packed 2D arrays (`logic [1:0][3:0] a` -> `a0, a1`)
    work = flatten_packed_2d_arrays(&work);

    // 6. Lower `always_comb` blocks into `assign` statements & `always_ff` -> `always`
    work = lower_always_comb_blocks(&work);
    work = work.replace("always_ff", "always");
    work = work.replace("'0", "1'b0").replace("'1", "1'b1");

    // 7. Determine which signals are driven by non-blocking `<=` inside clocked `always` blocks
    let mut clocked_lhs: BTreeSet<String> = BTreeSet::new();
    for line in work.lines() {
        if let Some((lhs, _)) = line.split_once("<=") {
            let sig = lhs
                .trim()
                .split('[')
                .next()
                .unwrap_or("")
                .split_whitespace()
                .last()
                .unwrap_or("")
                .trim();
            if !sig.is_empty() {
                clocked_lhs.insert(sig.to_string());
            }
        }
    }

    // 8. Normalize `logic` / `bit` declarations into `wire` / `reg`
    let mut final_out = String::with_capacity(work.len() + 64);
    for line in work.lines() {
        let mut l = line.to_string();
        l = l
            .replace("input logic", "input wire")
            .replace("input  logic", "input  wire")
            .replace("input bit", "input wire")
            .replace("output logic", "output wire")
            .replace("output  logic", "output  wire")
            .replace("output bit", "output wire");
        let trimmed = l.trim_start();
        let indent = &l[..l.len() - trimmed.len()];
        if let Some(rest) = trimmed
            .strip_prefix("logic ")
            .or_else(|| trimmed.strip_prefix("bit "))
        {
            // Check if any declared name on this line is driven by `<=`
            let mut after_br = rest.trim_start();
            while after_br.starts_with('[') {
                if let Some(rb) = after_br.find(']') {
                    after_br = after_br[rb + 1..].trim_start();
                } else {
                    break;
                }
            }
            let body = after_br.trim_end_matches(';');
            let is_reg = !body.contains('=')
                && body.split(',').any(|p| {
                    let n = p.trim().split('[').next().unwrap_or("").trim();
                    clocked_lhs.contains(n)
                });
            let kw = if is_reg { "reg" } else { "wire" };
            let _ = writeln!(final_out, "{indent}{kw} {rest}");
        } else {
            final_out.push_str(&l);
            final_out.push('\n');
        }
    }

    final_out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::formal::probe_verifier::{
        ProbingOptions, verify_verilog_probing_security_with_options,
    };

    #[test]
    fn sv_lower_handles_generate_for_2d_arrays_localparam_always_ff_and_always_comb() {
        let sv = r#"
module dom_vec_sv #(
    parameter int W = 4
) (
    input  logic              clk,
    input  logic              rst_n,
    input  logic [1:0][W-1:0] a,
    input  logic [1:0][W-1:0] b,
    input  logic [W-1:0]      z0,
    output logic [1:0][W-1:0] q
);
    localparam int LAST = W - 1;
    logic [LAST:0] r_d00, r_d11, r_t01, r_t10;

    generate
        for (genvar i = 0; i < W; i++) begin : g_lane
            logic d00_w, d11_w, t01_w, t10_w;
            always_comb begin
                d00_w = a[0][i] & b[0][i];
                d11_w = a[1][i] & b[1][i];
                t01_w = (a[0][i] & b[1][i]) ^ z0[i];
                t10_w = (a[1][i] & b[0][i]) ^ z0[i];
            end
            always_ff @(posedge clk or negedge rst_n) begin
                if (!rst_n) begin
                    r_d00[i] <= '0;
                    r_d11[i] <= '0;
                    r_t01[i] <= '0;
                    r_t10[i] <= '0;
                end else begin
                    r_d00[i] <= d00_w;
                    r_d11[i] <= d11_w;
                    r_t01[i] <= t01_w;
                    r_t10[i] <= t10_w;
                end
            end
            assign q[0][i] = r_d00[i] ^ r_t01[i];
            assign q[1][i] = r_d11[i] ^ r_t10[i];
        end
    endgenerate
endmodule
"#;
        let lowered = lower_systemverilog_to_verilog2001(sv);
        assert!(lowered.contains("input  wire [3:0] a0"), "got:\n{lowered}");
        assert!(lowered.contains("input  wire [3:0] a1"), "got:\n{lowered}");
        assert!(lowered.contains("g_lane_3__t10_w"), "got:\n{lowered}");

        let rep = verify_verilog_probing_security_with_options(
            sv,
            &ProbingOptions {
                order: 1,
                check_transitions: true,
                top_module: None,
            },
        )
        .expect("SV dom_vec_sv must parse and verify");
        assert_eq!(rep.module_name, "dom_vec_sv");
        assert!(
            rep.probing_secure && rep.transition_secure,
            "dom_vec_sv MUST pass d=1 glitch + transition probing, got findings: {:?}",
            rep.findings
        );
        assert_eq!(rep.total_registers, 16);
    }

    #[test]
    fn sv_lower_handles_typedef_enum_and_always_comb_if_else() {
        let sv = r#"
module sv_enum_mux (
    input  logic phase,
    input  logic a0, input logic a1,
    output logic y
);
    typedef enum logic [1:0] { SEL_A0 = 0, SEL_A1 = 1 } sel_t;
    always_comb begin
        if (phase) y = a1;
        else y = a0;
    end
endmodule
"#;
        let lowered = lower_systemverilog_to_verilog2001(sv);
        assert!(
            lowered.contains("assign y = (phase) ? (a1) : (a0);"),
            "got:\n{lowered}"
        );
    }
}
