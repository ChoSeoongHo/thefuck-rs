//! Python `str` semantics that differ from the Rust standard library.
//!
//! Rules were written against Python 3 string methods; these helpers keep the
//! exact whitespace, line-break and slicing behaviour so ported rules match.

/// `str.isspace()` for a single character (Rust's `char::is_whitespace` misses U+001C..U+001F).
pub fn is_space(c: char) -> bool {
    c.is_whitespace() || ('\u{1c}'..='\u{1f}').contains(&c)
}

/// `str.strip()`
pub fn strip(s: &str) -> &str {
    s.trim_matches(is_space)
}

/// `str.lstrip()`
pub fn lstrip(s: &str) -> &str {
    s.trim_start_matches(is_space)
}

/// `str.rstrip()`
pub fn rstrip(s: &str) -> &str {
    s.trim_end_matches(is_space)
}

/// `str.strip(chars)`
pub fn strip_chars<'a>(s: &'a str, chars: &str) -> &'a str {
    s.trim_matches(|c| chars.contains(c))
}

/// `str.lstrip(chars)`
pub fn lstrip_chars<'a>(s: &'a str, chars: &str) -> &'a str {
    s.trim_start_matches(|c| chars.contains(c))
}

/// `str.rstrip(chars)`
pub fn rstrip_chars<'a>(s: &'a str, chars: &str) -> &'a str {
    s.trim_end_matches(|c| chars.contains(c))
}

/// `str.split()` without arguments.
pub fn split_ws(s: &str) -> Vec<&str> {
    s.split(is_space).filter(|p| !p.is_empty()).collect()
}

/// `str.split(None, maxsplit)`.
pub fn split_ws_n(s: &str, maxsplit: usize) -> Vec<&str> {
    let mut result = Vec::new();
    let mut rest = lstrip(s);
    while !rest.is_empty() {
        if result.len() == maxsplit {
            result.push(rest);
            return result;
        }
        match rest.find(is_space) {
            Some(i) => {
                result.push(&rest[..i]);
                rest = lstrip(&rest[i..]);
            }
            None => {
                result.push(rest);
                rest = "";
            }
        }
    }
    result
}

/// `str.split(sep, maxsplit)` (`maxsplit` counts splits like Python).
pub fn split_n<'a>(s: &'a str, sep: &str, maxsplit: usize) -> Vec<&'a str> {
    s.splitn(maxsplit + 1, sep).collect()
}

/// `str.rsplit(sep, maxsplit)`.
pub fn rsplit_n<'a>(s: &'a str, sep: &str, maxsplit: usize) -> Vec<&'a str> {
    let mut parts: Vec<&str> = s.rsplitn(maxsplit + 1, sep).collect();
    parts.reverse();
    parts
}

fn is_line_break(c: char) -> bool {
    matches!(c, '\n' | '\r' | '\u{0b}' | '\u{0c}' | '\u{1c}' | '\u{1d}' | '\u{1e}' | '\u{85}' | '\u{2028}' | '\u{2029}')
}

/// `str.splitlines()` (Python recognises more line boundaries than `str::lines`).
pub fn splitlines(s: &str) -> Vec<&str> {
    let mut lines = Vec::new();
    let mut start = 0;
    let mut chars = s.char_indices().peekable();
    while let Some((i, c)) = chars.next() {
        if is_line_break(c) {
            lines.push(&s[start..i]);
            let mut end = i + c.len_utf8();
            if c == '\r'
                && let Some(&(j, '\n')) = chars.peek()
            {
                chars.next();
                end = j + 1;
            }
            start = end;
        }
    }
    if start < s.len() {
        lines.push(&s[start..]);
    }
    lines
}

/// Number of code points (`len(s)` in Python).
pub fn len(s: &str) -> usize {
    s.chars().count()
}

fn resolve_index(index: isize, len: usize) -> usize {
    if index < 0 {
        let from_end = index.unsigned_abs();
        len.saturating_sub(from_end)
    } else {
        (index as usize).min(len)
    }
}

/// `s[start:end]` with code-point indices and Python's negative-index rules.
pub fn slice(s: &str, start: Option<isize>, end: Option<isize>) -> String {
    let chars: Vec<char> = s.chars().collect();
    let n = chars.len();
    let a = start.map_or(0, |i| resolve_index(i, n));
    let b = end.map_or(n, |i| resolve_index(i, n));
    if a >= b {
        return String::new();
    }
    chars[a..b].iter().collect()
}

/// `s[index]` with Python's negative-index rules; panics like `IndexError` when out of range.
pub fn char_at(s: &str, index: isize) -> char {
    let chars: Vec<char> = s.chars().collect();
    let n = chars.len() as isize;
    let i = if index < 0 { n + index } else { index };
    if i < 0 || i >= n {
        panic!("IndexError: string index out of range");
    }
    chars[i as usize]
}

/// `items[start:]` for a sequence with Python's negative-index rules.
pub fn tail<T>(items: &[T], start: isize) -> &[T] {
    &items[resolve_index(start, items.len())..]
}

/// `items[start:end]` for a sequence with Python's negative-index rules.
pub fn sub<T>(items: &[T], start: Option<isize>, end: Option<isize>) -> &[T] {
    let n = items.len();
    let a = start.map_or(0, |i| resolve_index(i, n));
    let b = end.map_or(n, |i| resolve_index(i, n));
    if a >= b { &items[0..0] } else { &items[a..b] }
}

/// `items[index]` with negative indices; panics like `IndexError` when out of range.
pub fn at<T>(items: &[T], index: isize) -> &T {
    let n = items.len() as isize;
    let i = if index < 0 { n + index } else { index };
    if i < 0 || i >= n {
        panic!("IndexError: list index out of range");
    }
    &items[i as usize]
}

/// `str.capitalize()`
pub fn capitalize(s: &str) -> String {
    let mut chars = s.chars();
    match chars.next() {
        Some(first) => {
            let mut out: String = first.to_uppercase().collect();
            out.push_str(&chars.as_str().to_lowercase());
            out
        }
        None => String::new(),
    }
}

/// `int(s)` for base-10 strings; `None` where Python raises `ValueError`.
pub fn parse_int(s: &str) -> Option<i64> {
    let s = strip(s);
    let (negative, digits) = match s.as_bytes().first() {
        Some(b'-') => (true, &s[1..]),
        Some(b'+') => (false, &s[1..]),
        _ => (false, s),
    };
    if digits.is_empty() || digits.starts_with('_') || digits.ends_with('_') || digits.contains("__") {
        return None;
    }
    let mut value: i64 = 0;
    for c in digits.chars() {
        if c == '_' {
            continue;
        }
        let d = c.to_digit(10)? as i64;
        value = value.checked_mul(10)?.checked_add(d)?;
    }
    Some(if negative { -value } else { value })
}

/// Python's `bytes.decode('utf-8')`: invalid input raises `UnicodeDecodeError`
/// with CPython's message.
pub fn decode_utf8(bytes: &[u8]) -> String {
    let err = match std::str::from_utf8(bytes) {
        Ok(text) => return text.to_string(),
        Err(err) => err,
    };
    let start = err.valid_up_to();
    let (end, reason) = match err.error_len() {
        None => (bytes.len(), "unexpected end of data"),
        Some(len) if matches!(bytes[start], 0x80..=0xC1 | 0xF5..=0xFF) => (start + len, "invalid start byte"),
        Some(len) => (start + len, "invalid continuation byte"),
    };
    if end - start == 1 {
        panic!(
            "UnicodeDecodeError: 'utf-8' codec can't decode byte 0x{:02x} in position {start}: {reason}",
            bytes[start]
        )
    }
    panic!("UnicodeDecodeError: 'utf-8' codec can't decode bytes in position {start}-{}: {reason}", end - 1)
}

/// Python's `bytes.decode('utf-8', errors='ignore')`.
pub fn decode_utf8_ignore(bytes: &[u8]) -> String {
    let mut out = String::with_capacity(bytes.len());
    let mut rest = bytes;
    loop {
        match std::str::from_utf8(rest) {
            Ok(valid) => {
                out.push_str(valid);
                return out;
            }
            Err(err) => {
                let (valid, after) = rest.split_at(err.valid_up_to());
                out.push_str(std::str::from_utf8(valid).expect("prefix validated"));
                let skip = err.error_len().unwrap_or(after.len());
                rest = &after[skip..];
            }
        }
    }
}

/// Python text-mode `readlines()` with universal newlines: `\r`, `\n`, `\r\n` all end a line
/// and are translated to `\n`.
pub fn readlines_universal(text: &str) -> Vec<String> {
    let mut lines = Vec::new();
    let mut current = String::new();
    let mut chars = text.chars().peekable();
    while let Some(c) = chars.next() {
        match c {
            '\r' => {
                if chars.peek() == Some(&'\n') {
                    chars.next();
                }
                current.push('\n');
                lines.push(std::mem::take(&mut current));
            }
            '\n' => {
                current.push('\n');
                lines.push(std::mem::take(&mut current));
            }
            _ => current.push(c),
        }
    }
    if !current.is_empty() {
        lines.push(current);
    }
    lines
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn strip_uses_python_whitespace() {
        assert_eq!(strip("\u{1c} a \u{85}"), "a");
        assert_eq!(split_ws(" a\tb\u{1f}c  "), vec!["a", "b", "c"]);
    }

    #[test]
    fn splitlines_matches_python() {
        assert_eq!(splitlines("a\r\nb\rc\nd\u{0b}e\n"), vec!["a", "b", "c", "d", "e"]);
        assert_eq!(splitlines(""), Vec::<&str>::new());
        assert_eq!(splitlines("\n"), vec![""]);
    }

    #[test]
    fn slicing_matches_python() {
        assert_eq!(slice("café", Some(-2), None), "fé");
        assert_eq!(slice("abc", Some(5), None), "");
        assert_eq!(slice("abcdef", Some(1), Some(-1)), "bcde");
        assert_eq!(tail(&[1, 2, 3], -5), &[1, 2, 3]);
        assert_eq!(*at(&[1, 2, 3], -1), 3);
    }

    #[test]
    fn split_ws_n_matches_python() {
        assert_eq!(split_ws_n("  a b  c ", 1), vec!["a", "b  c "]);
        assert_eq!(split_ws_n("a b", 0), vec!["a b"]);
    }

    #[test]
    fn parse_int_matches_python() {
        assert_eq!(parse_int(" 1_000 "), Some(1000));
        assert_eq!(parse_int("-5"), Some(-5));
        assert_eq!(parse_int("1__0"), None);
        assert_eq!(parse_int("wrong"), None);
        assert_eq!(parse_int(""), None);
    }

    #[test]
    fn decode_raises_like_python() {
        assert_eq!(decode_utf8(b"a\xc3\xa9"), "a\u{e9}");
        for (bytes, message) in [
            (&b"ab\xffc"[..], "byte 0xff in position 2: invalid start byte"),
            (b"\x80", "byte 0x80 in position 0: invalid start byte"),
            (b"x\xe2\x28\xa1", "byte 0xe2 in position 1: invalid continuation byte"),
            (b"\xe2\x82\x28", "bytes in position 0-1: invalid continuation byte"),
            (b"\xed\xa0\x80", "byte 0xed in position 0: invalid continuation byte"),
            (b"ok\xe2\x82", "bytes in position 2-3: unexpected end of data"),
            (b"\xf0", "byte 0xf0 in position 0: unexpected end of data"),
        ] {
            let err = crate::exc::catch(|| decode_utf8(bytes)).unwrap_err();
            assert_eq!(err.message, format!("UnicodeDecodeError: 'utf-8' codec can't decode {message}"));
        }
    }

    #[test]
    fn decode_ignore_drops_invalid_bytes() {
        assert_eq!(decode_utf8_ignore(b"a\xffb\xc3\xa9"), "abé");
    }

    #[test]
    fn readlines_universal_newlines() {
        assert_eq!(readlines_universal("a\r\nb\rc\nd"), vec!["a\n", "b\n", "c\n", "d"]);
    }
}
