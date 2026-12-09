//! Port of Python's `shlex.split` (POSIX mode, `whitespace_split=True`, no comments)
//! and `shlex.quote`.

use std::fmt;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ShlexError(pub &'static str);

impl fmt::Display for ShlexError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.0)
    }
}

impl std::error::Error for ShlexError {}

const WHITESPACE: &str = " \t\r\n";
const QUOTES: &str = "'\"";
const ESCAPE: char = '\\';
const ESCAPED_QUOTES: &str = "\"";

#[derive(Clone, Copy, PartialEq)]
enum State {
    Space,
    Word,
    Quote(char),
    Escape,
    Eof,
}

/// `shlex.split(s)`; `Err` where Python raises `ValueError`.
pub fn split(s: &str) -> Result<Vec<String>, ShlexError> {
    let mut chars = s.chars();
    let mut state = State::Space;
    let mut tokens = Vec::new();

    loop {
        let mut token = String::new();
        let mut quoted = false;
        let mut escaped_state = State::Word;
        loop {
            let next = chars.next();
            match state {
                State::Eof => break,
                State::Space => match next {
                    None => {
                        state = State::Eof;
                        break;
                    }
                    Some(c) if WHITESPACE.contains(c) => {
                        if !token.is_empty() || quoted {
                            break;
                        }
                    }
                    Some(ESCAPE) => {
                        escaped_state = State::Word;
                        state = State::Escape;
                    }
                    Some(c) if QUOTES.contains(c) => state = State::Quote(c),
                    Some(c) => {
                        token.push(c);
                        state = State::Word;
                    }
                },
                State::Quote(q) => {
                    quoted = true;
                    match next {
                        None => return Err(ShlexError("No closing quotation")),
                        Some(c) if c == q => state = State::Word,
                        Some(ESCAPE) if ESCAPED_QUOTES.contains(q) => {
                            escaped_state = State::Quote(q);
                            state = State::Escape;
                        }
                        Some(c) => token.push(c),
                    }
                }
                State::Escape => {
                    let Some(c) = next else {
                        return Err(ShlexError("No escaped character"));
                    };
                    if let State::Quote(q) = escaped_state
                        && c != ESCAPE
                        && c != q
                    {
                        token.push(ESCAPE);
                    }
                    token.push(c);
                    state = escaped_state;
                }
                State::Word => match next {
                    None => {
                        state = State::Eof;
                        break;
                    }
                    Some(c) if WHITESPACE.contains(c) => {
                        state = State::Space;
                        if !token.is_empty() || quoted {
                            break;
                        }
                    }
                    Some(c) if QUOTES.contains(c) => state = State::Quote(c),
                    Some(ESCAPE) => {
                        escaped_state = State::Word;
                        state = State::Escape;
                    }
                    Some(c) => token.push(c),
                },
            }
        }
        if !quoted && token.is_empty() {
            return Ok(tokens);
        }
        tokens.push(token);
    }
}

fn is_safe(c: char) -> bool {
    c.is_ascii_alphanumeric() || "_@%+=:,./-".contains(c)
}

/// `shlex.quote(s)`
pub fn quote(s: &str) -> String {
    if s.is_empty() {
        return "''".to_string();
    }
    if s.chars().all(is_safe) {
        return s.to_string();
    }
    format!("'{}'", s.replace('\'', "'\"'\"'"))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sp(s: &str) -> Vec<String> {
        split(s).unwrap()
    }

    #[test]
    fn splits_like_python() {
        assert_eq!(sp("git commit -m 'a b'"), vec!["git", "commit", "-m", "a b"]);
        assert_eq!(sp(r#"echo "a \"b\" \c""#), vec!["echo", r#"a "b" \c"#]);
        assert_eq!(sp(r"a\ b c"), vec!["a b", "c"]);
        assert_eq!(sp("a '' b"), vec!["a", "", "b"]);
        assert_eq!(sp("a'b'c"), vec!["abc"]);
        assert_eq!(sp("  "), Vec::<String>::new());
        assert_eq!(sp("''"), vec![""]);
        assert_eq!(sp(r"'a\b'"), vec![r"a\b"]);
        assert_eq!(sp("a\u{a0}b"), vec!["a\u{a0}b"]);
        assert_eq!(sp("a#b c"), vec!["a#b", "c"]);
    }

    #[test]
    fn reports_errors_like_python() {
        assert_eq!(split("echo 'a"), Err(ShlexError("No closing quotation")));
        assert_eq!(split("echo a\\"), Err(ShlexError("No escaped character")));
    }

    #[test]
    fn quotes_like_python() {
        assert_eq!(quote(""), "''");
        assert_eq!(quote("abc-1.2/x"), "abc-1.2/x");
        assert_eq!(quote("a b"), "'a b'");
        assert_eq!(quote("it's"), "'it'\"'\"'s'");
        assert_eq!(quote("café"), "'café'");
    }
}
