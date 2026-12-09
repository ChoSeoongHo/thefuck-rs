//! Python `re` module semantics on top of `fancy_regex`.
//!
//! Patterns are written in Python syntax and translated so that behaviour
//! matches CPython: `$` also matches before a trailing newline, `\Z` is the
//! absolute end, a `{` that does not start a quantifier is literal, `\s`
//! includes U+001C..U+001F, and iteration allows an empty match right after a
//! non-empty one (Python 3.7+). Regex failures panic, mirroring the exception
//! Python would raise.

use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;

pub const IGNORECASE: u32 = 1;
pub const MULTILINE: u32 = 2;
pub const DOTALL: u32 = 4;
pub const VERBOSE: u32 = 8;

#[derive(Clone, Copy, PartialEq, Eq, Hash)]
enum Anchor {
    Search,
    Start,
    Full,
}

pub struct Regex {
    inner: fancy_regex::Regex,
    group_count: usize,
}

thread_local! {
    static CACHE: RefCell<HashMap<(String, u32, Anchor), Rc<Regex>>> = RefCell::new(HashMap::new());
}

fn leading_flags(pattern: &str, mut flags: u32) -> (u32, &str) {
    let mut rest = pattern;
    while let Some(body) = rest.strip_prefix("(?") {
        let end = body.find(')');
        let Some(end) = end else { break };
        let letters = &body[..end];
        if letters.is_empty() || !letters.chars().all(|c| "aiLmsux".contains(c)) {
            break;
        }
        for c in letters.chars() {
            flags |= match c {
                'i' => IGNORECASE,
                'm' => MULTILINE,
                's' => DOTALL,
                'x' => VERBOSE,
                _ => 0,
            };
        }
        rest = &body[end + 1..];
    }
    (flags, rest)
}

fn is_quantifier(chars: &[char], start: usize) -> Option<(usize, String)> {
    // chars[start] == '{'
    let mut i = start + 1;
    let mut lo = String::new();
    while i < chars.len() && chars[i].is_ascii_digit() {
        lo.push(chars[i]);
        i += 1;
    }
    if i < chars.len() && chars[i] == '}' {
        return if lo.is_empty() { None } else { Some((i, format!("{{{lo}}}"))) };
    }
    if i >= chars.len() || chars[i] != ',' {
        return None;
    }
    i += 1;
    let mut hi = String::new();
    while i < chars.len() && chars[i].is_ascii_digit() {
        hi.push(chars[i]);
        i += 1;
    }
    if i < chars.len() && chars[i] == '}' {
        if lo.is_empty() && hi.is_empty() {
            return None;
        }
        let lo = if lo.is_empty() { "0".to_string() } else { lo };
        return Some((i, format!("{{{lo},{hi}}}")));
    }
    None
}

const RUST_META: &str = "\\.+*?()|[]{}^$#&-~";

fn push_literal(out: &mut String, c: char) {
    if RUST_META.contains(c) {
        out.push('\\');
        out.push(c);
    } else if c == ' ' {
        out.push_str("\\x20");
    } else if c == '\n' {
        out.push_str("\\n");
    } else if c == '\t' {
        out.push_str("\\t");
    } else {
        out.push(c);
    }
}

/// Translates a Python pattern (without leading global flags) to fancy-regex syntax.
fn translate(pattern: &str, multiline: bool) -> String {
    let chars: Vec<char> = pattern.chars().collect();
    let mut out = String::with_capacity(pattern.len() + 16);
    let mut i = 0;
    let mut in_class = false;
    let mut class_start = false;
    while i < chars.len() {
        let c = chars[i];
        if c == '\\' && i + 1 < chars.len() {
            let n = chars[i + 1];
            i += 2;
            match n {
                'Z' if !in_class => out.push_str("\\z"),
                's' => out.push_str(if in_class { "\\s\\x1c-\\x1f" } else { "[\\s\\x1c-\\x1f]" }),
                'S' if !in_class => out.push_str("[^\\s\\x1c-\\x1f]"),
                'b' if in_class => out.push_str("\\x08"),
                '0' => {
                    let mut digits = String::from("0");
                    while digits.len() < 3 && i < chars.len() && ('0'..='7').contains(&chars[i]) {
                        digits.push(chars[i]);
                        i += 1;
                    }
                    let value = u32::from_str_radix(&digits, 8).expect("octal digits");
                    out.push_str(&format!("\\x{{{value:x}}}"));
                }
                '1'..='9' if in_class => {
                    let mut digits = String::from(n);
                    while digits.len() < 3 && i < chars.len() && ('0'..='7').contains(&chars[i]) {
                        digits.push(chars[i]);
                        i += 1;
                    }
                    let value = u32::from_str_radix(&digits, 8).unwrap_or(0);
                    out.push_str(&format!("\\x{{{value:x}}}"));
                }
                c2 if c2.is_ascii_alphanumeric() => {
                    out.push('\\');
                    out.push(c2);
                }
                c2 => push_literal(&mut out, c2),
            }
            class_start = false;
            continue;
        }
        if in_class {
            match c {
                ']' if !class_start => {
                    in_class = false;
                    out.push(']');
                }
                '^' if class_start && out.ends_with('[') => out.push('^'),
                '[' | '&' | '~' | ']' => {
                    out.push('\\');
                    out.push(c);
                }
                '-' if out.ends_with('-') && !out.ends_with("\\-") => out.push_str("\\-"),
                _ => out.push(c),
            }
            // `[^` keeps the "first char" state for a following `]`.
            class_start = c == '^' && class_start && out.ends_with("[^");
            i += 1;
            continue;
        }
        match c {
            '[' => {
                in_class = true;
                class_start = true;
                out.push('[');
            }
            '$' => {
                if multiline {
                    out.push('$');
                } else {
                    out.push_str("(?=\\n?\\z)");
                }
            }
            '{' => match is_quantifier(&chars, i) {
                Some((end, quant)) => {
                    out.push_str(&quant);
                    i = end;
                }
                None => out.push_str("\\{"),
            },
            '}' => out.push_str("\\}"),
            '(' if chars.get(i + 1) == Some(&'?') => {
                let rest: String = chars[i..].iter().take(4).collect();
                if rest.starts_with("(?#") {
                    while i < chars.len() && chars[i] != ')' {
                        i += 1;
                    }
                } else if rest.starts_with("(?P=") {
                    let close = chars[i..].iter().position(|&ch| ch == ')').expect("unterminated group") + i;
                    let name: String = chars[i + 4..close].iter().collect();
                    out.push_str(&format!("\\k<{name}>"));
                    i = close;
                } else {
                    out.push('(');
                }
            }
            _ => out.push(c),
        }
        i += 1;
    }
    out
}

fn build(pattern: &str, flags: u32, anchor: Anchor) -> Regex {
    let (flags, body) = leading_flags(pattern, flags);
    let translated = translate(body, flags & MULTILINE != 0);
    let mut prefix = String::new();
    if flags & (IGNORECASE | MULTILINE | DOTALL | VERBOSE) != 0 {
        prefix.push_str("(?");
        if flags & IGNORECASE != 0 {
            prefix.push('i');
        }
        if flags & MULTILINE != 0 {
            prefix.push('m');
        }
        if flags & DOTALL != 0 {
            prefix.push('s');
        }
        if flags & VERBOSE != 0 {
            prefix.push('x');
        }
        prefix.push(')');
    }
    let full = match anchor {
        Anchor::Search => format!("{prefix}{translated}"),
        Anchor::Start => format!("{prefix}\\A(?:{translated})"),
        Anchor::Full => format!("{prefix}\\A(?:{translated})\\z"),
    };
    let inner = fancy_regex::RegexBuilder::new(&full)
        .backtrack_limit(usize::MAX / 2)
        .build()
        .unwrap_or_else(|e| panic!("re.error: {e} in pattern {pattern:?}"));
    let group_count = inner.captures_len() - 1;
    Regex { inner, group_count }
}

fn get(pattern: &str, flags: u32, anchor: Anchor) -> Rc<Regex> {
    let key = (pattern.to_string(), flags, anchor);
    if let Some(found) = CACHE.with(|c| c.borrow().get(&key).cloned()) {
        return found;
    }
    let regex = Rc::new(build(pattern, flags, anchor));
    CACHE.with(|c| c.borrow_mut().insert(key, regex.clone()));
    regex
}

/// A match object (`re.Match`). Offsets are byte offsets into the searched text.
pub struct Match<'t> {
    text: &'t str,
    spans: Vec<Option<(usize, usize)>>,
    names: Vec<(String, usize)>,
}

impl<'t> Match<'t> {
    fn from_captures(regex: &Regex, text: &'t str, caps: &fancy_regex::Captures<'t, str>) -> Self {
        let spans = (0..=regex.group_count).map(|i| caps.get(i).map(|m| (m.start(), m.end()))).collect();
        let names =
            regex.inner.capture_names().enumerate().filter_map(|(i, n)| n.map(|n| (n.to_string(), i))).collect();
        Match { text, spans, names }
    }

    /// `m.group(0)`
    pub fn as_str(&self) -> &'t str {
        self.group(0).expect("group 0 always participates")
    }

    /// `m.group(i)`; `None` when the group did not participate. Panics on an invalid index.
    pub fn group(&self, i: usize) -> Option<&'t str> {
        match self.spans.get(i) {
            Some(span) => span.map(|(s, e)| &self.text[s..e]),
            None => panic!("IndexError: no such group"),
        }
    }

    /// `m.group(i)` for a group that must have participated (Python code that would
    /// otherwise fail on `None`).
    pub fn at(&self, i: usize) -> &'t str {
        self.group(i).unwrap_or_else(|| panic!("TypeError: group {i} did not participate"))
    }

    /// `m.group('name')`
    pub fn name(&self, name: &str) -> Option<&'t str> {
        let index = self
            .names
            .iter()
            .find(|(n, _)| n == name)
            .map(|(_, i)| *i)
            .unwrap_or_else(|| panic!("IndexError: no such group {name:?}"));
        self.group(index)
    }

    /// `m.groups()` with `None` for non-participating groups.
    pub fn groups(&self) -> Vec<Option<&'t str>> {
        (1..self.spans.len()).map(|i| self.group(i)).collect()
    }

    pub fn start(&self) -> usize {
        self.spans[0].expect("group 0").0
    }

    pub fn end(&self) -> usize {
        self.spans[0].expect("group 0").1
    }

    pub fn span(&self, i: usize) -> Option<(usize, usize)> {
        self.spans[i]
    }

    pub fn group_count(&self) -> usize {
        self.spans.len() - 1
    }

    /// `m.expand(template)` with Python replacement syntax.
    pub fn expand(&self, template: &str) -> String {
        let mut out = String::new();
        for piece in parse_template(template, self.spans.len() - 1, &self.names) {
            match piece {
                TemplatePiece::Literal(s) => out.push_str(&s),
                TemplatePiece::Group(i) => out.push_str(self.group(i).unwrap_or("")),
            }
        }
        out
    }
}

fn next_char_boundary(text: &str, pos: usize) -> usize {
    let mut p = pos + 1;
    while p < text.len() && !text.is_char_boundary(p) {
        p += 1;
    }
    p
}

fn captures_at<'t>(regex: &Regex, text: &'t str, pos: usize) -> Option<fancy_regex::Captures<'t, str>> {
    regex.inner.captures_from_pos(text, pos).unwrap_or_else(|e| panic!("re.error: {e}"))
}

/// Iterates matches with CPython's empty-match rules.
fn iterate<'t>(regex: &Regex, text: &'t str, limit: usize) -> Vec<Match<'t>> {
    let mut found = Vec::new();
    let mut pos = 0;
    let mut must_advance = false;
    while pos <= text.len() && (limit == 0 || found.len() < limit) {
        let Some(mut caps) = captures_at(regex, text, pos) else { break };
        let mut m = caps.get(0).expect("group 0");
        if must_advance && m.start() == pos && m.end() == pos {
            if pos >= text.len() {
                break;
            }
            match captures_at(regex, text, next_char_boundary(text, pos)) {
                Some(c) => {
                    caps = c;
                    m = caps.get(0).expect("group 0");
                }
                None => break,
            }
        }
        let (start, end) = (m.start(), m.end());
        found.push(Match::from_captures(regex, text, &caps));
        must_advance = start == end;
        pos = end;
    }
    found
}

/// `re.search(pattern, text, flags)`
pub fn search_flags<'t>(pattern: &str, text: &'t str, flags: u32) -> Option<Match<'t>> {
    let regex = get(pattern, flags, Anchor::Search);
    captures_at(&regex, text, 0).map(|c| Match::from_captures(&regex, text, &c))
}

/// `re.search(pattern, text)`
pub fn search<'t>(pattern: &str, text: &'t str) -> Option<Match<'t>> {
    search_flags(pattern, text, 0)
}

/// `re.match(pattern, text, flags)` (anchored at the start only).
pub fn match_flags<'t>(pattern: &str, text: &'t str, flags: u32) -> Option<Match<'t>> {
    let regex = get(pattern, flags, Anchor::Start);
    captures_at(&regex, text, 0).map(|c| Match::from_captures(&regex, text, &c))
}

/// `re.match(pattern, text)`
pub fn match_<'t>(pattern: &str, text: &'t str) -> Option<Match<'t>> {
    match_flags(pattern, text, 0)
}

/// `re.fullmatch(pattern, text)`
pub fn fullmatch<'t>(pattern: &str, text: &'t str) -> Option<Match<'t>> {
    let regex = get(pattern, 0, Anchor::Full);
    captures_at(&regex, text, 0).map(|c| Match::from_captures(&regex, text, &c))
}

/// `re.finditer(pattern, text, flags)`
pub fn finditer_flags<'t>(pattern: &str, text: &'t str, flags: u32) -> Vec<Match<'t>> {
    let regex = get(pattern, flags, Anchor::Search);
    iterate(&regex, text, 0)
}

/// `re.finditer(pattern, text)`
pub fn finditer<'t>(pattern: &str, text: &'t str) -> Vec<Match<'t>> {
    finditer_flags(pattern, text, 0)
}

/// `re.findall(pattern, text, flags)` for patterns with zero or one group.
pub fn findall_flags(pattern: &str, text: &str, flags: u32) -> Vec<String> {
    let regex = get(pattern, flags, Anchor::Search);
    assert!(regex.group_count <= 1, "findall with several groups: use findall_groups");
    iterate(&regex, text, 0)
        .into_iter()
        .map(|m| if regex.group_count == 0 { m.as_str().to_string() } else { m.group(1).unwrap_or("").to_string() })
        .collect()
}

/// `re.findall(pattern, text)` for patterns with zero or one group.
pub fn findall(pattern: &str, text: &str) -> Vec<String> {
    findall_flags(pattern, text, 0)
}

/// `re.findall(pattern, text, flags)` for patterns with several groups (list of tuples).
pub fn findall_groups_flags(pattern: &str, text: &str, flags: u32) -> Vec<Vec<String>> {
    let regex = get(pattern, flags, Anchor::Search);
    iterate(&regex, text, 0)
        .into_iter()
        .map(|m| m.groups().into_iter().map(|g| g.unwrap_or("").to_string()).collect())
        .collect()
}

/// `re.findall(pattern, text)` for patterns with several groups (list of tuples).
pub fn findall_groups(pattern: &str, text: &str) -> Vec<Vec<String>> {
    findall_groups_flags(pattern, text, 0)
}

enum TemplatePiece {
    Literal(String),
    Group(usize),
}

fn parse_template(template: &str, groups: usize, names: &[(String, usize)]) -> Vec<TemplatePiece> {
    let chars: Vec<char> = template.chars().collect();
    let mut pieces = Vec::new();
    let mut literal = String::new();
    let mut i = 0;
    let add_group = |pieces: &mut Vec<TemplatePiece>, literal: &mut String, index: usize| {
        if index > groups {
            panic!("re.error: invalid group reference {index}");
        }
        if !literal.is_empty() {
            pieces.push(TemplatePiece::Literal(std::mem::take(literal)));
        }
        pieces.push(TemplatePiece::Group(index));
    };
    while i < chars.len() {
        let c = chars[i];
        if c != '\\' || i + 1 >= chars.len() {
            literal.push(c);
            i += 1;
            continue;
        }
        let n = chars[i + 1];
        i += 2;
        match n {
            'g' => {
                if chars.get(i) != Some(&'<') {
                    panic!("re.error: missing <");
                }
                let close = chars[i..].iter().position(|&ch| ch == '>').expect("re.error: missing >") + i;
                let name: String = chars[i + 1..close].iter().collect();
                i = close + 1;
                let index = match name.parse::<usize>() {
                    Ok(idx) => idx,
                    Err(_) => names
                        .iter()
                        .find(|(n, _)| *n == name)
                        .map(|(_, idx)| *idx)
                        .unwrap_or_else(|| panic!("IndexError: unknown group name {name:?}")),
                };
                add_group(&mut pieces, &mut literal, index);
            }
            '0' => {
                let mut digits = String::from("0");
                while digits.len() < 3 && i < chars.len() && ('0'..='7').contains(&chars[i]) {
                    digits.push(chars[i]);
                    i += 1;
                }
                let value = u32::from_str_radix(&digits, 8).expect("octal") & 0xff;
                literal.push(char::from_u32(value).expect("byte value"));
            }
            '1'..='9' => {
                let mut digits = String::from(n);
                let mut octal = false;
                if i < chars.len() && chars[i].is_ascii_digit() {
                    digits.push(chars[i]);
                    i += 1;
                    if ('0'..='7').contains(&n)
                        && ('0'..='7').contains(&digits.chars().nth(1).expect("two digits"))
                        && i < chars.len()
                        && ('0'..='7').contains(&chars[i])
                    {
                        digits.push(chars[i]);
                        i += 1;
                        octal = true;
                        let value = u32::from_str_radix(&digits, 8).expect("octal");
                        if value > 0o377 {
                            panic!("re.error: octal escape value {digits} outside of range 0-0o377");
                        }
                        literal.push(char::from_u32(value).expect("byte value"));
                    }
                }
                if !octal {
                    add_group(&mut pieces, &mut literal, digits.parse().expect("digits"));
                }
            }
            'a' => literal.push('\u{07}'),
            'b' => literal.push('\u{08}'),
            'f' => literal.push('\u{0c}'),
            'n' => literal.push('\n'),
            'r' => literal.push('\r'),
            't' => literal.push('\t'),
            'v' => literal.push('\u{0b}'),
            '\\' => literal.push('\\'),
            other if other.is_ascii_alphabetic() => panic!("re.error: bad escape \\{other}"),
            other => {
                literal.push('\\');
                literal.push(other);
            }
        }
    }
    if !literal.is_empty() {
        pieces.push(TemplatePiece::Literal(literal));
    }
    pieces
}

fn substitute<F: FnMut(&Match) -> String>(regex: &Regex, text: &str, count: usize, mut repl: F) -> (String, usize) {
    let matches = iterate(regex, text, count);
    let mut out = String::with_capacity(text.len());
    let mut last = 0;
    for m in &matches {
        out.push_str(&text[last..m.start()]);
        out.push_str(&repl(m));
        last = m.end();
    }
    out.push_str(&text[last..]);
    (out, matches.len())
}

/// `re.sub(pattern, repl, text, count, flags)` with Python template syntax (`\1`, `\g<name>`).
pub fn sub_flags(pattern: &str, repl: &str, text: &str, count: usize, flags: u32) -> String {
    let regex = get(pattern, flags, Anchor::Search);
    let names: Vec<(String, usize)> =
        regex.inner.capture_names().enumerate().filter_map(|(i, n)| n.map(|n| (n.to_string(), i))).collect();
    let pieces = parse_template(repl, regex.group_count, &names);
    substitute(&regex, text, count, |m| {
        let mut out = String::new();
        for piece in &pieces {
            match piece {
                TemplatePiece::Literal(s) => out.push_str(s),
                TemplatePiece::Group(i) => out.push_str(m.group(*i).unwrap_or("")),
            }
        }
        out
    })
    .0
}

/// `re.sub(pattern, repl, text)`
pub fn sub(pattern: &str, repl: &str, text: &str) -> String {
    sub_flags(pattern, repl, text, 0, 0)
}

/// `re.sub(pattern, repl, text, count=count)`
pub fn sub_count(pattern: &str, repl: &str, text: &str, count: usize) -> String {
    sub_flags(pattern, repl, text, count, 0)
}

/// `re.sub(pattern, function, text, count, flags)`
pub fn sub_fn<F: FnMut(&Match) -> String>(pattern: &str, repl: F, text: &str, count: usize, flags: u32) -> String {
    let regex = get(pattern, flags, Anchor::Search);
    substitute(&regex, text, count, repl).0
}

/// `re.split(pattern, text, maxsplit)`; captured groups are included like Python.
pub fn split(pattern: &str, text: &str, maxsplit: usize) -> Vec<Option<String>> {
    let regex = get(pattern, 0, Anchor::Search);
    let mut out = Vec::new();
    let mut last = 0;
    for m in iterate(&regex, text, maxsplit) {
        out.push(Some(text[last..m.start()].to_string()));
        for g in m.groups() {
            out.push(g.map(str::to_string));
        }
        last = m.end();
    }
    out.push(Some(text[last..].to_string()));
    out
}

/// `re.escape(s)` (Python 3.7+ escapes only special characters).
pub fn escape(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for c in s.chars() {
        match c {
            '\t' => out.push_str("\\\t"),
            '\n' => out.push_str("\\\n"),
            '\r' => out.push_str("\\\r"),
            '\u{0b}' => out.push_str("\\\u{0b}"),
            '\u{0c}' => out.push_str("\\\u{0c}"),
            _ if "()[]{}?*+-|^$\\.&~# ".contains(c) => {
                out.push('\\');
                out.push(c);
            }
            _ => out.push(c),
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dollar_matches_before_trailing_newline() {
        assert!(search("foo$", "foo\n").is_some());
        assert!(search("foo$", "foo\nbar").is_none());
        assert!(search("foo\\Z", "foo\n").is_none());
        assert!(search("(?m)^bar$", "foo\nbar\nbaz").is_some());
        assert_eq!(sub("a$", "b", "a\n"), "b\n");
    }

    #[test]
    fn match_is_anchored_at_start_only() {
        assert!(match_("b", "ab").is_none());
        assert!(match_("a|b", "bx").is_some());
        assert!(fullmatch("a|ab", "ab").is_some());
    }

    #[test]
    fn literal_braces_and_escapes() {
        assert!(search("{file}", "x {file} y").is_some());
        assert!(search("a{2}", "aa").is_some());
        assert!(search("a{,2}b", "aab").is_some());
        assert!(search("\\'x\\'", "'x'").is_some());
        assert!(search(&escape("a b-c.d"), "a b-c.d").is_some());
        assert!(search("[[]", "[").is_some());
        assert!(search("[a&&b]", "&").is_some());
    }

    #[test]
    fn lookaround_and_named_groups() {
        let m = search("(?<=Invalid choice: ')(.*)(?=', maybe you meant:)", "Invalid choice: 'xx', maybe you meant:")
            .unwrap();
        assert_eq!(m.at(1), "xx");
        let m = search(r"(?P<port>\d+)", "port 8080").unwrap();
        assert_eq!(m.name("port"), Some("8080"));
        assert!(search(r"(?P<q>['\x22])x(?P=q)", "'x'").is_some());
    }

    #[test]
    fn sub_templates_like_python() {
        assert_eq!(sub(r"\bmkdir (.*)", "mkdir -p \\1", "mkdir foo/bar"), "mkdir -p foo/bar");
        assert_eq!(sub(r"(?P<a>x)", "[\\g<a>\\g<1>]", "axb"), "a[xx]b");
        assert_eq!(sub("x", "\\n", "x"), "\n");
        assert_eq!(sub("(a)|b", "[\\1]", "ab"), "[a][]");
        assert_eq!(sub_count("a", "b", "aaa", 1), "baa");
        assert_eq!(sub("x", "$1", "x"), "$1");
    }

    #[test]
    fn empty_matches_follow_python_37_rules() {
        assert_eq!(sub("x*", "-", "abxd"), "-a-b--d-");
        assert_eq!(findall("x*", "axb"), vec!["", "x", "", ""]);
    }

    #[test]
    fn findall_with_groups() {
        assert_eq!(findall(r"'(\w+)'", "'a' and 'b'"), vec!["a", "b"]);
        assert_eq!(findall_groups(r"(\w)=(\d)?", "a=1 b="), vec![vec!["a", "1"], vec!["b", ""]]);
    }

    #[test]
    fn whitespace_class_includes_python_separators() {
        assert!(search(r"a\sb", "a\u{1f}b").is_some());
        assert!(search(r"a[\s]b", "a\u{1c}b").is_some());
    }

    #[test]
    fn flags() {
        assert!(search_flags("ABC", "xabc", IGNORECASE).is_some());
        assert!(search("(?i)ABC", "xabc").is_some());
        assert!(match_flags("^b", "a\nb", MULTILINE).is_none());
        assert!(search_flags("^b", "a\nb", MULTILINE).is_some());
    }

    #[test]
    fn split_like_python() {
        assert_eq!(split(r"(,)", "a,b", 0), vec![Some("a".to_string()), Some(",".to_string()), Some("b".to_string())]);
    }
}
