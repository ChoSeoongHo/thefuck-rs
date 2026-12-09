//! Python values as they appear in thefuck settings: repr, truthiness and a
//! parser for the literal subset of `settings.py`.
//!
//! The original executes `settings.py` as Python. The port evaluates the
//! documented form of that file: assignments of literals (strings, numbers,
//! booleans, `None`, lists, tuples, dicts), names imported from `thefuck.const`,
//! previously assigned names, `+` concatenation and `+=`. Anything else is
//! reported as a load failure, just like a Python error in the file.

use std::fmt;

#[derive(Debug, Clone)]
pub enum PyValue {
    None,
    Bool(bool),
    Int(i64),
    Float(f64),
    Str(String),
    List(Vec<PyValue>),
    Tuple(Vec<PyValue>),
    Dict(Vec<(PyValue, PyValue)>),
    /// `thefuck.const.ALL_ENABLED`
    AllEnabled,
    /// `pathlib.Path`
    Path(String),
}

impl PartialEq for PyValue {
    fn eq(&self, other: &Self) -> bool {
        use PyValue::*;
        match (self, other) {
            (None, None) | (AllEnabled, AllEnabled) => true,
            (Str(a), Str(b)) | (Path(a), Path(b)) => a == b,
            (List(a), List(b)) | (Tuple(a), Tuple(b)) => a == b,
            (Dict(a), Dict(b)) => {
                a.len() == b.len() && a.iter().all(|(k, v)| b.iter().any(|(k2, v2)| k == k2 && v == v2))
            }
            _ => match (self.as_number(), other.as_number()) {
                (Some(a), Some(b)) => a == b,
                _ => false,
            },
        }
    }
}

impl From<&str> for PyValue {
    fn from(s: &str) -> Self {
        PyValue::Str(s.to_string())
    }
}

impl From<String> for PyValue {
    fn from(s: String) -> Self {
        PyValue::Str(s)
    }
}

impl From<bool> for PyValue {
    fn from(b: bool) -> Self {
        PyValue::Bool(b)
    }
}

impl From<i64> for PyValue {
    fn from(i: i64) -> Self {
        PyValue::Int(i)
    }
}

impl From<Vec<&str>> for PyValue {
    fn from(items: Vec<&str>) -> Self {
        PyValue::List(items.into_iter().map(PyValue::from).collect())
    }
}

impl PyValue {
    pub fn as_number(&self) -> Option<f64> {
        match self {
            PyValue::Bool(b) => Some(if *b { 1.0 } else { 0.0 }),
            PyValue::Int(i) => Some(*i as f64),
            PyValue::Float(f) => Some(*f),
            _ => None,
        }
    }

    pub fn as_int(&self) -> Option<i64> {
        match self {
            PyValue::Bool(b) => Some(*b as i64),
            PyValue::Int(i) => Some(*i),
            PyValue::Float(f) => Some(f.trunc() as i64),
            _ => None,
        }
    }

    pub fn as_str(&self) -> Option<&str> {
        match self {
            PyValue::Str(s) => Some(s),
            _ => None,
        }
    }

    /// Items of a list or tuple.
    pub fn items(&self) -> &[PyValue] {
        match self {
            PyValue::List(v) | PyValue::Tuple(v) => v,
            _ => &[],
        }
    }

    /// String items of a list or tuple (non-strings are rendered with `str()`).
    pub fn str_items(&self) -> Vec<String> {
        self.items().iter().map(PyValue::to_str).collect()
    }

    pub fn dict_get(&self, key: &str) -> Option<&PyValue> {
        match self {
            PyValue::Dict(items) => items.iter().rev().find(|(k, _)| k.as_str() == Some(key)).map(|(_, v)| v),
            _ => None,
        }
    }

    /// Python truthiness.
    pub fn truthy(&self) -> bool {
        match self {
            PyValue::None => false,
            PyValue::Bool(b) => *b,
            PyValue::Int(i) => *i != 0,
            PyValue::Float(f) => *f != 0.0,
            PyValue::Str(s) => !s.is_empty(),
            PyValue::List(v) | PyValue::Tuple(v) => !v.is_empty(),
            PyValue::Dict(v) => !v.is_empty(),
            PyValue::AllEnabled | PyValue::Path(_) => true,
        }
    }

    /// `str(value)`
    pub fn to_str(&self) -> String {
        match self {
            PyValue::Str(s) | PyValue::Path(s) => s.clone(),
            other => other.repr(),
        }
    }

    /// `repr(value)`
    pub fn repr(&self) -> String {
        match self {
            PyValue::None => "None".into(),
            PyValue::Bool(true) => "True".into(),
            PyValue::Bool(false) => "False".into(),
            PyValue::Int(i) => i.to_string(),
            PyValue::Float(f) => float_repr(*f),
            PyValue::Str(s) => str_repr(s),
            PyValue::List(items) => format!("[{}]", items.iter().map(PyValue::repr).collect::<Vec<_>>().join(", ")),
            PyValue::Tuple(items) if items.len() == 1 => format!("({},)", items[0].repr()),
            PyValue::Tuple(items) => format!("({})", items.iter().map(PyValue::repr).collect::<Vec<_>>().join(", ")),
            PyValue::Dict(items) => format!(
                "{{{}}}",
                items.iter().map(|(k, v)| format!("{}: {}", k.repr(), v.repr())).collect::<Vec<_>>().join(", ")
            ),
            PyValue::AllEnabled => crate::consts::ALL_ENABLED_REPR.into(),
            // `PurePath.__repr__` shows `as_posix()`.
            PyValue::Path(p) => {
                let posix = if cfg!(windows) { p.replace('\\', "/") } else { p.clone() };
                format!("{}({})", path_class(), str_repr(&posix))
            }
        }
    }
}

pub fn path_class() -> &'static str {
    if cfg!(windows) { "WindowsPath" } else { "PosixPath" }
}

impl fmt::Display for PyValue {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.to_str())
    }
}

fn is_printable(c: char) -> bool {
    if c == ' ' {
        return true;
    }
    if c.is_control() || c.is_whitespace() {
        return false;
    }
    let cp = c as u32;
    let format_chars = matches!(cp,
        0xAD | 0x600..=0x605 | 0x61C | 0x6DD | 0x70F | 0x890..=0x891 | 0x8E2 | 0x180E | 0x200B..=0x200F
        | 0x202A..=0x202E | 0x2060..=0x2064 | 0x2066..=0x206F | 0xFEFF | 0xFFF9..=0xFFFB | 0x110BD | 0x110CD
        | 0x13430..=0x1343F | 0x1BCA0..=0x1BCA3 | 0x1D173..=0x1D17A | 0xE0001 | 0xE0020..=0xE007F);
    let private_or_surrogate = matches!(cp, 0xE000..=0xF8FF | 0xF0000..=0x10FFFF);
    !(format_chars || private_or_surrogate)
}

/// `repr(str)`
pub fn str_repr(s: &str) -> String {
    let quote = if s.contains('\'') && !s.contains('"') { '"' } else { '\'' };
    let mut out = String::with_capacity(s.len() + 2);
    out.push(quote);
    for c in s.chars() {
        match c {
            '\\' => out.push_str("\\\\"),
            '\t' => out.push_str("\\t"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            c if c == quote => {
                out.push('\\');
                out.push(c);
            }
            c if (c as u32) < 0x20 || c as u32 == 0x7f => out.push_str(&format!("\\x{:02x}", c as u32)),
            c if (c as u32) < 0x7f || is_printable(c) => out.push(c),
            c if (c as u32) <= 0xff => out.push_str(&format!("\\x{:02x}", c as u32)),
            c if (c as u32) <= 0xffff => out.push_str(&format!("\\u{:04x}", c as u32)),
            c => out.push_str(&format!("\\U{:08x}", c as u32)),
        }
    }
    out.push(quote);
    out
}

/// `repr(float)` (shortest round-trip digits, Python's fixed/scientific switch).
pub fn float_repr(f: f64) -> String {
    if f.is_nan() {
        return "nan".into();
    }
    if f.is_infinite() {
        return if f > 0.0 { "inf".into() } else { "-inf".into() };
    }
    let sci = format!("{:e}", f);
    let (mantissa, exp) = sci.split_once('e').expect("exponent");
    let exp: i32 = exp.parse().expect("exponent digits");
    let negative = mantissa.starts_with('-');
    let digits: String = mantissa.chars().filter(|c| c.is_ascii_digit()).collect();
    let sign = if negative { "-" } else { "" };
    if (-4..16).contains(&exp) {
        let point = exp + 1;
        let body = if point <= 0 {
            format!("0.{}{}", "0".repeat((-point) as usize), digits)
        } else if point as usize >= digits.len() {
            format!("{}{}.0", digits, "0".repeat(point as usize - digits.len()))
        } else {
            format!("{}.{}", &digits[..point as usize], &digits[point as usize..])
        };
        format!("{sign}{body}")
    } else {
        let mant = if digits.len() > 1 { format!("{}.{}", &digits[..1], &digits[1..]) } else { digits.clone() };
        format!("{sign}{mant}e{}{:02}", if exp < 0 { '-' } else { '+' }, exp.abs())
    }
}

// ---------------------------------------------------------------------------
// settings.py evaluation
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, PartialEq)]
enum Tok {
    Name(String),
    Str(String),
    Int(i64),
    Float(f64),
    Op(String),
    Newline,
}

fn tokenize(src: &str) -> Result<Vec<Tok>, String> {
    let chars: Vec<char> = src.chars().collect();
    let mut toks = Vec::new();
    let mut i = 0;
    let mut depth = 0i32;
    while i < chars.len() {
        let c = chars[i];
        if c == '#' {
            while i < chars.len() && chars[i] != '\n' {
                i += 1;
            }
            continue;
        }
        if c == '\\' && chars.get(i + 1) == Some(&'\n') {
            i += 2;
            continue;
        }
        if c == '\n' || c == ';' {
            if depth == 0 && toks.last() != Some(&Tok::Newline) && !toks.is_empty() {
                toks.push(Tok::Newline);
            }
            i += 1;
            continue;
        }
        if c.is_whitespace() {
            i += 1;
            continue;
        }
        if c.is_alphabetic() || c == '_' {
            let start = i;
            while i < chars.len() && (chars[i].is_alphanumeric() || chars[i] == '_') {
                i += 1;
            }
            let word: String = chars[start..i].iter().collect();
            let lower = word.to_lowercase();
            if i < chars.len()
                && (chars[i] == '\'' || chars[i] == '"')
                && ["r", "u", "b", "br", "rb"].contains(&lower.as_str())
            {
                let raw = lower.contains('r');
                let (s, next) = read_string(&chars, i, raw)?;
                toks.push(Tok::Str(s));
                i = next;
                continue;
            }
            toks.push(Tok::Name(word));
            continue;
        }
        if c == '\'' || c == '"' {
            let (s, next) = read_string(&chars, i, false)?;
            toks.push(Tok::Str(s));
            i = next;
            continue;
        }
        if c.is_ascii_digit() || (c == '.' && chars.get(i + 1).is_some_and(|d| d.is_ascii_digit())) {
            let start = i;
            while i < chars.len()
                && (chars[i].is_ascii_alphanumeric()
                    || chars[i] == '_'
                    || chars[i] == '.'
                    || ((chars[i] == '+' || chars[i] == '-') && matches!(chars[i - 1], 'e' | 'E')))
            {
                i += 1;
            }
            let text: String = chars[start..i].iter().filter(|&&ch| ch != '_').collect();
            let lower = text.to_lowercase();
            if let Some(hex) = lower.strip_prefix("0x") {
                toks.push(Tok::Int(i64::from_str_radix(hex, 16).map_err(|e| e.to_string())?));
            } else if let Some(oct) = lower.strip_prefix("0o") {
                toks.push(Tok::Int(i64::from_str_radix(oct, 8).map_err(|e| e.to_string())?));
            } else if let Some(bin) = lower.strip_prefix("0b") {
                toks.push(Tok::Int(i64::from_str_radix(bin, 2).map_err(|e| e.to_string())?));
            } else if lower.contains('.') || lower.contains('e') {
                toks.push(Tok::Float(lower.parse().map_err(|_| format!("invalid number {text}"))?));
            } else {
                toks.push(Tok::Int(lower.parse().map_err(|_| format!("invalid number {text}"))?));
            }
            continue;
        }
        let two: String = chars[i..chars.len().min(i + 2)].iter().collect();
        if two == "+=" {
            toks.push(Tok::Op(two));
            i += 2;
            continue;
        }
        match c {
            '[' | '(' | '{' => depth += 1,
            ']' | ')' | '}' => depth -= 1,
            _ => {}
        }
        if "[](){}:,=+-.*".contains(c) {
            toks.push(Tok::Op(c.to_string()));
            i += 1;
            continue;
        }
        return Err(format!("SyntaxError: invalid character {c:?}"));
    }
    if toks.last() != Some(&Tok::Newline) && !toks.is_empty() {
        toks.push(Tok::Newline);
    }
    Ok(toks)
}

fn read_string(chars: &[char], start: usize, raw: bool) -> Result<(String, usize), String> {
    let quote = chars[start];
    let triple = chars.get(start + 1) == Some(&quote) && chars.get(start + 2) == Some(&quote);
    let mut i = start + if triple { 3 } else { 1 };
    let mut out = String::new();
    loop {
        let Some(&c) = chars.get(i) else {
            return Err("SyntaxError: unterminated string literal".into());
        };
        if triple {
            if c == quote && chars.get(i + 1) == Some(&quote) && chars.get(i + 2) == Some(&quote) {
                return Ok((out, i + 3));
            }
        } else if c == quote {
            return Ok((out, i + 1));
        } else if c == '\n' {
            return Err("SyntaxError: unterminated string literal".into());
        }
        if c == '\\' && i + 1 < chars.len() {
            let n = chars[i + 1];
            if raw {
                out.push('\\');
                out.push(n);
                i += 2;
                continue;
            }
            i += 2;
            match n {
                '\n' => {}
                '\\' => out.push('\\'),
                '\'' => out.push('\''),
                '"' => out.push('"'),
                'a' => out.push('\u{07}'),
                'b' => out.push('\u{08}'),
                'f' => out.push('\u{0c}'),
                'n' => out.push('\n'),
                'r' => out.push('\r'),
                't' => out.push('\t'),
                'v' => out.push('\u{0b}'),
                'x' | 'u' | 'U' => {
                    let width = match n {
                        'x' => 2,
                        'u' => 4,
                        _ => 8,
                    };
                    let hex: String = chars.get(i..i + width).ok_or("SyntaxError: truncated escape")?.iter().collect();
                    let cp = u32::from_str_radix(&hex, 16).map_err(|_| "SyntaxError: bad escape")?;
                    out.push(char::from_u32(cp).ok_or("SyntaxError: bad escape")?);
                    i += width;
                }
                '0'..='7' => {
                    let mut digits = String::from(n);
                    while digits.len() < 3 && i < chars.len() && ('0'..='7').contains(&chars[i]) {
                        digits.push(chars[i]);
                        i += 1;
                    }
                    let cp = u32::from_str_radix(&digits, 8).expect("octal");
                    out.push(char::from_u32(cp).ok_or("SyntaxError: bad escape")?);
                }
                other => {
                    out.push('\\');
                    out.push(other);
                }
            }
            continue;
        }
        out.push(c);
        i += 1;
    }
}

struct Evaluator {
    toks: Vec<Tok>,
    pos: usize,
    names: Vec<(String, PyValue)>,
    const_aliases: Vec<String>,
}

fn const_member(name: &str) -> Result<PyValue, String> {
    match name {
        "DEFAULT_RULES" => Ok(PyValue::List(vec![PyValue::AllEnabled])),
        "ALL_ENABLED" => Ok(PyValue::AllEnabled),
        "DEFAULT_PRIORITY" => Ok(PyValue::Int(crate::consts::DEFAULT_PRIORITY)),
        "DEFAULT_SETTINGS" => Ok(PyValue::Dict(
            crate::consts::default_settings().into_iter().map(|(k, v)| (PyValue::from(k), v)).collect(),
        )),
        _ => Err(format!("ImportError: cannot import name '{name}' from 'thefuck.const'")),
    }
}

impl Evaluator {
    fn peek(&self) -> Option<&Tok> {
        self.toks.get(self.pos)
    }

    fn next(&mut self) -> Result<Tok, String> {
        let tok = self.toks.get(self.pos).cloned().ok_or("SyntaxError: unexpected EOF")?;
        self.pos += 1;
        Ok(tok)
    }

    fn expect_op(&mut self, op: &str) -> Result<(), String> {
        match self.next()? {
            Tok::Op(o) if o == op => Ok(()),
            other => Err(format!("SyntaxError: expected {op:?}, got {other:?}")),
        }
    }

    fn is_op(&self, op: &str) -> bool {
        matches!(self.peek(), Some(Tok::Op(o)) if o == op)
    }

    fn assign(&mut self, name: String, value: PyValue) {
        self.names.retain(|(n, _)| *n != name);
        self.names.push((name, value));
    }

    fn dotted_name(&mut self) -> Result<String, String> {
        let mut parts = vec![match self.next()? {
            Tok::Name(n) => n,
            other => return Err(format!("SyntaxError: expected name, got {other:?}")),
        }];
        while self.is_op(".") {
            self.pos += 1;
            match self.next()? {
                Tok::Name(n) => parts.push(n),
                other => return Err(format!("SyntaxError: expected name, got {other:?}")),
            }
        }
        Ok(parts.join("."))
    }

    fn statement(&mut self) -> Result<(), String> {
        match self.peek() {
            Some(Tok::Name(n)) if n == "from" => {
                self.pos += 1;
                let module = self.dotted_name()?;
                match self.next()? {
                    Tok::Name(n) if n == "import" => {}
                    _ => return Err("SyntaxError: expected import".into()),
                }
                let parenthesized = self.is_op("(");
                if parenthesized {
                    self.pos += 1;
                }
                loop {
                    if self.is_op("*") {
                        self.pos += 1;
                        if module != "thefuck.const" {
                            return Err(format!("ModuleNotFoundError: unsupported import from '{module}'"));
                        }
                        for name in ["DEFAULT_RULES", "ALL_ENABLED", "DEFAULT_PRIORITY", "DEFAULT_SETTINGS"] {
                            self.assign(name.into(), const_member(name)?);
                        }
                    } else {
                        let name = match self.next()? {
                            Tok::Name(n) => n,
                            other => return Err(format!("SyntaxError: unexpected {other:?}")),
                        };
                        let alias = if matches!(self.peek(), Some(Tok::Name(n)) if n == "as") {
                            self.pos += 1;
                            match self.next()? {
                                Tok::Name(n) => n,
                                _ => return Err("SyntaxError: expected alias".into()),
                            }
                        } else {
                            name.clone()
                        };
                        match (module.as_str(), name.as_str()) {
                            ("thefuck.const", _) => {
                                let value = const_member(&name)?;
                                self.assign(alias, value);
                            }
                            ("thefuck", "const") => self.const_aliases.push(alias),
                            _ => return Err(format!("ModuleNotFoundError: unsupported import from '{module}'")),
                        }
                    }
                    if self.is_op(",") {
                        self.pos += 1;
                        continue;
                    }
                    break;
                }
                if parenthesized {
                    self.expect_op(")")?;
                }
            }
            Some(Tok::Name(n)) if n == "import" => {
                self.pos += 1;
                let module = self.dotted_name()?;
                if module != "thefuck.const" && module != "thefuck" {
                    return Err(format!("ModuleNotFoundError: unsupported import '{module}'"));
                }
                if matches!(self.peek(), Some(Tok::Name(n)) if n == "as") {
                    self.pos += 1;
                    match self.next()? {
                        Tok::Name(alias) if module == "thefuck.const" => self.const_aliases.push(alias),
                        Tok::Name(_) => {}
                        _ => return Err("SyntaxError: expected alias".into()),
                    }
                } else if module == "thefuck.const" {
                    self.const_aliases.push("thefuck.const".into());
                }
            }
            Some(Tok::Name(_)) => {
                let target = self.dotted_name()?;
                if target.contains('.') {
                    return Err(format!("SyntaxError: unsupported assignment target {target}"));
                }
                match self.next()? {
                    Tok::Op(o) if o == "=" => {
                        let value = self.expr()?;
                        self.assign(target, value);
                    }
                    Tok::Op(o) if o == "+=" => {
                        let current = self.lookup(&target)?;
                        let rhs = self.expr()?;
                        let value = add(current, rhs)?;
                        self.assign(target, value);
                    }
                    other => return Err(format!("SyntaxError: unexpected {other:?}")),
                }
            }
            other => return Err(format!("SyntaxError: unexpected {other:?}")),
        }
        match self.next()? {
            Tok::Newline => Ok(()),
            other => Err(format!("SyntaxError: unexpected {other:?}")),
        }
    }

    fn lookup(&self, name: &str) -> Result<PyValue, String> {
        if let Some((_, v)) = self.names.iter().find(|(n, _)| n == name) {
            return Ok(v.clone());
        }
        match name {
            "True" => Ok(PyValue::Bool(true)),
            "False" => Ok(PyValue::Bool(false)),
            "None" => Ok(PyValue::None),
            _ => {
                if let Some((module, member)) = name.rsplit_once('.')
                    && self.const_aliases.iter().any(|a| a == module)
                {
                    return const_member(member)
                        .map_err(|_| format!("AttributeError: module 'thefuck.const' has no attribute '{member}'"));
                }
                Err(format!("NameError: name '{name}' is not defined"))
            }
        }
    }

    fn expr(&mut self) -> Result<PyValue, String> {
        let first = self.term()?;
        if self.is_op(",") {
            let mut items = vec![first];
            while self.is_op(",") {
                self.pos += 1;
                if matches!(self.peek(), Some(Tok::Newline) | None) {
                    break;
                }
                items.push(self.term()?);
            }
            return Ok(PyValue::Tuple(items));
        }
        Ok(first)
    }

    fn term(&mut self) -> Result<PyValue, String> {
        let mut value = self.unary()?;
        while self.is_op("+") {
            self.pos += 1;
            let rhs = self.unary()?;
            value = add(value, rhs)?;
        }
        Ok(value)
    }

    fn unary(&mut self) -> Result<PyValue, String> {
        if self.is_op("-") {
            self.pos += 1;
            return match self.unary()? {
                PyValue::Int(i) => Ok(PyValue::Int(-i)),
                PyValue::Float(f) => Ok(PyValue::Float(-f)),
                PyValue::Bool(b) => Ok(PyValue::Int(-(b as i64))),
                _ => Err("TypeError: bad operand type for unary -".into()),
            };
        }
        if self.is_op("+") {
            self.pos += 1;
            return self.unary();
        }
        self.atom()
    }

    fn sequence(&mut self, close: &str) -> Result<(Vec<PyValue>, bool), String> {
        let mut items = Vec::new();
        let mut trailing_comma = false;
        while !self.is_op(close) {
            items.push(self.term()?);
            trailing_comma = false;
            if self.is_op(",") {
                self.pos += 1;
                trailing_comma = true;
            } else {
                break;
            }
        }
        self.expect_op(close)?;
        Ok((items, trailing_comma))
    }

    fn atom(&mut self) -> Result<PyValue, String> {
        match self.next()? {
            Tok::Str(mut s) => {
                while let Some(Tok::Str(more)) = self.peek() {
                    s.push_str(more);
                    self.pos += 1;
                }
                Ok(PyValue::Str(s))
            }
            Tok::Int(i) => Ok(PyValue::Int(i)),
            Tok::Float(f) => Ok(PyValue::Float(f)),
            Tok::Name(n) => {
                let mut name = n;
                while self.is_op(".") {
                    self.pos += 1;
                    match self.next()? {
                        Tok::Name(m) => {
                            name.push('.');
                            name.push_str(&m);
                        }
                        _ => return Err("SyntaxError: expected attribute".into()),
                    }
                }
                self.lookup(&name)
            }
            Tok::Op(o) if o == "[" => Ok(PyValue::List(self.sequence("]")?.0)),
            Tok::Op(o) if o == "(" => {
                let (items, trailing) = self.sequence(")")?;
                if items.len() == 1 && !trailing {
                    Ok(items.into_iter().next().expect("one item"))
                } else {
                    Ok(PyValue::Tuple(items))
                }
            }
            Tok::Op(o) if o == "{" => {
                let mut items = Vec::new();
                while !self.is_op("}") {
                    let key = self.term()?;
                    self.expect_op(":")?;
                    let value = self.term()?;
                    items.retain(|(k, _): &(PyValue, PyValue)| *k != key);
                    items.push((key, value));
                    if self.is_op(",") {
                        self.pos += 1;
                    } else {
                        break;
                    }
                }
                self.expect_op("}")?;
                Ok(PyValue::Dict(items))
            }
            other => Err(format!("SyntaxError: unexpected {other:?}")),
        }
    }
}

fn add(lhs: PyValue, rhs: PyValue) -> Result<PyValue, String> {
    use PyValue::*;
    Ok(match (lhs, rhs) {
        (List(mut a), List(b)) => {
            a.extend(b);
            List(a)
        }
        (Tuple(mut a), Tuple(b)) => {
            a.extend(b);
            Tuple(a)
        }
        (Str(a), Str(b)) => Str(a + &b),
        (a, b) => match (&a, &b) {
            (Int(x), Int(y)) => Int(x + y),
            _ => match (a.as_number(), b.as_number()) {
                (Some(x), Some(y)) if matches!(a, Float(_)) || matches!(b, Float(_)) => Float(x + y),
                (Some(_), Some(_)) => Int(a.as_int().unwrap_or(0) + b.as_int().unwrap_or(0)),
                _ => {
                    return Err(format!("TypeError: unsupported operand type(s) for +: {} and {}", a.repr(), b.repr()));
                }
            },
        },
    })
}

/// Evaluates a `settings.py` source and returns the module namespace in assignment order.
pub fn eval_settings_source(src: &str) -> Result<Vec<(String, PyValue)>, String> {
    let toks = tokenize(src)?;
    let mut evaluator = Evaluator { toks, pos: 0, names: Vec::new(), const_aliases: Vec::new() };
    while evaluator.pos < evaluator.toks.len() {
        evaluator.statement()?;
    }
    Ok(evaluator.names)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn repr_matches_python() {
        assert_eq!(PyValue::from("it's").repr(), "\"it's\"");
        assert_eq!(PyValue::from("a\nb\u{200b}é").repr(), "'a\\nb\\u200bé'");
        assert_eq!(PyValue::List(vec![PyValue::AllEnabled]).repr(), "[<const: All rules enabled>]");
        assert_eq!(PyValue::Tuple(vec![PyValue::Int(1)]).repr(), "(1,)");
        assert_eq!(float_repr(3.0), "3.0");
        assert_eq!(float_repr(0.1), "0.1");
        assert_eq!(float_repr(1e16), "1e+16");
        assert_eq!(float_repr(1.5e-5), "1.5e-05");
        assert_eq!(float_repr(123456.789), "123456.789");
    }

    #[test]
    fn path_repr_uses_posix_form() {
        let path = PyValue::Path(crate::conf::path_str(&["/home/u/.config", "thefuck"]));
        let expected = if cfg!(windows) {
            "WindowsPath('/home/u/.config/thefuck')"
        } else {
            "PosixPath('/home/u/.config/thefuck')"
        };
        assert_eq!(path.repr(), expected);
    }

    #[test]
    fn default_settings_lines_match_python() {
        let lines: Vec<String> =
            crate::consts::default_settings().iter().map(|(k, v)| format!("# {} = {}", k, v.repr())).collect();
        assert_eq!(lines[0], "# rules = [<const: All rules enabled>]");
        assert_eq!(lines[10], "# slow_commands = ['lein', 'react-native', 'gradle', './gradlew', 'vagrant']");
        assert_eq!(lines[14], "# env = {'LC_ALL': 'C', 'LANG': 'C', 'GIT_TRACE': '1'}");
        assert_eq!(lines[7], "# history_limit = None");
    }

    #[test]
    fn evaluates_documented_settings() {
        let src = "# comment\nfrom thefuck.const import DEFAULT_RULES\nrules = DEFAULT_RULES + ['sudo',\n  'no_command']\nexclude_rules = ['git_push']\nrequire_confirmation = True\nwait_command = 10\npriority = {'sudo': 100, \"no_command\": 9999}\nhistory_limit = None\nwait_slow_command = 2.5; num_close_matches = -1\nslow_commands = ('a' 'b',)\n";
        let ns = eval_settings_source(src).unwrap();
        let get = |k: &str| ns.iter().find(|(n, _)| n == k).unwrap().1.clone();
        assert_eq!(get("rules").repr(), "[<const: All rules enabled>, 'sudo', 'no_command']");
        assert_eq!(get("priority").dict_get("no_command"), Some(&PyValue::Int(9999)));
        assert_eq!(get("wait_slow_command"), PyValue::Float(2.5));
        assert_eq!(get("num_close_matches"), PyValue::Int(-1));
        assert_eq!(get("slow_commands").repr(), "('ab',)");
        assert_eq!(get("history_limit"), PyValue::None);
    }

    #[test]
    fn reports_unsupported_code_as_errors() {
        assert!(eval_settings_source("rules = DEFAULT_RULES").unwrap_err().contains("NameError"));
        assert!(eval_settings_source("import os\n").is_err());
        assert!(eval_settings_source("rules = [\n").is_err());
        assert!(eval_settings_source("x = foo()\n").is_err());
    }

    #[test]
    fn const_module_access() {
        let ns = eval_settings_source("from thefuck import const\nrules = const.DEFAULT_RULES + ['x']\nrules += ['y']")
            .unwrap();
        assert_eq!(ns[0].1.repr(), "[<const: All rules enabled>, 'x', 'y']");
    }
}
