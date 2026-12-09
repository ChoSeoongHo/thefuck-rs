//! Port of `pprint.pformat` (width 80, indent 1, sorted dicts) for [`PyValue`].

use crate::pyvalue::{PyValue, str_repr};

const WIDTH: usize = 80;

fn chars(s: &str) -> usize {
    s.chars().count()
}

fn sorted_items(items: &[(PyValue, PyValue)]) -> Vec<&(PyValue, PyValue)> {
    let mut sorted: Vec<&(PyValue, PyValue)> = items.iter().collect();
    sorted.sort_by_key(|(k, _)| k.repr());
    sorted
}

/// `safe_repr` with sorted dictionaries.
fn repr(value: &PyValue) -> String {
    match value {
        PyValue::Dict(items) => format!(
            "{{{}}}",
            sorted_items(items).iter().map(|(k, v)| format!("{}: {}", repr(k), repr(v))).collect::<Vec<_>>().join(", ")
        ),
        PyValue::List(items) => format!("[{}]", items.iter().map(repr).collect::<Vec<_>>().join(", ")),
        PyValue::Tuple(items) if items.len() == 1 => format!("({},)", repr(&items[0])),
        PyValue::Tuple(items) => format!("({})", items.iter().map(repr).collect::<Vec<_>>().join(", ")),
        other => other.repr(),
    }
}

pub fn pformat(value: &PyValue) -> String {
    let mut out = String::new();
    format(value, &mut out, 0, 0, 0);
    out
}

fn format(value: &PyValue, out: &mut String, indent: usize, allowance: usize, level: usize) {
    let rep = repr(value);
    let max_width = WIDTH as isize - indent as isize - allowance as isize;
    if chars(&rep) as isize > max_width {
        match value {
            PyValue::Dict(items) => {
                out.push('{');
                if !items.is_empty() {
                    format_dict_items(&sorted_items(items), out, indent, allowance + 1, level + 1);
                }
                out.push('}');
                return;
            }
            PyValue::List(items) => {
                out.push('[');
                format_items(items, out, indent, allowance + 1, level + 1);
                out.push(']');
                return;
            }
            PyValue::Tuple(items) => {
                out.push('(');
                let end = if items.len() == 1 { ",)" } else { ")" };
                format_items(items, out, indent, allowance + end.len(), level + 1);
                out.push_str(end);
                return;
            }
            PyValue::Str(s) if !s.is_empty() => {
                format_str(s, out, indent, allowance, level + 1);
                return;
            }
            _ => {}
        }
    }
    out.push_str(&rep);
}

fn format_dict_items(items: &[&(PyValue, PyValue)], out: &mut String, indent: usize, allowance: usize, level: usize) {
    let indent = indent + 1;
    let delimnl = format!(",\n{}", " ".repeat(indent));
    let last_index = items.len() - 1;
    for (i, (key, ent)) in items.iter().enumerate() {
        let last = i == last_index;
        let rep = repr(key);
        out.push_str(&rep);
        out.push_str(": ");
        format(ent, out, indent + chars(&rep) + 2, if last { allowance } else { 1 }, level);
        if !last {
            out.push_str(&delimnl);
        }
    }
}

fn format_items(items: &[PyValue], out: &mut String, indent: usize, allowance: usize, level: usize) {
    let indent = indent + 1;
    let delimnl = format!(",\n{}", " ".repeat(indent));
    let mut delim = String::new();
    for (i, ent) in items.iter().enumerate() {
        let last = i == items.len() - 1;
        out.push_str(&delim);
        delim = delimnl.clone();
        format(ent, out, indent, if last { allowance } else { 1 }, level);
    }
}

fn split_keepends(s: &str) -> Vec<String> {
    let mut lines = Vec::new();
    let mut current = String::new();
    let mut it = s.chars().peekable();
    while let Some(c) = it.next() {
        current.push(c);
        let is_break = matches!(
            c,
            '\n' | '\r' | '\u{0b}' | '\u{0c}' | '\u{1c}' | '\u{1d}' | '\u{1e}' | '\u{85}' | '\u{2028}' | '\u{2029}'
        );
        if is_break {
            if c == '\r' && it.peek() == Some(&'\n') {
                current.push(it.next().expect("peeked"));
            }
            lines.push(std::mem::take(&mut current));
        }
    }
    if !current.is_empty() {
        lines.push(current);
    }
    lines
}

/// `re.findall(r'\S*\s*', line)` without the trailing empty match.
fn word_parts(line: &str) -> Vec<String> {
    let mut parts = Vec::new();
    let mut current = String::new();
    let mut in_space = false;
    for c in line.chars() {
        let space = crate::pystr::is_space(c);
        if !space && in_space {
            parts.push(std::mem::take(&mut current));
            in_space = false;
        }
        if space {
            in_space = true;
        }
        current.push(c);
    }
    if !current.is_empty() {
        parts.push(current);
    }
    parts
}

fn format_str(s: &str, out: &mut String, mut indent: usize, mut allowance: usize, level: usize) {
    let lines = split_keepends(s);
    if level == 1 {
        indent += 1;
        allowance += 1;
    }
    let max_width = WIDTH as isize - indent as isize;
    let mut max_width1 = max_width;
    let mut chunks: Vec<String> = Vec::new();
    let mut rep = String::new();
    for (i, line) in lines.iter().enumerate() {
        rep = str_repr(line);
        if i == lines.len() - 1 {
            max_width1 -= allowance as isize;
        }
        if chars(&rep) as isize <= max_width1 {
            chunks.push(rep.clone());
        } else {
            let parts = word_parts(line);
            let mut max_width2 = max_width;
            let mut current = String::new();
            for (j, part) in parts.iter().enumerate() {
                let candidate = format!("{current}{part}");
                if j == parts.len() - 1 && i == lines.len() - 1 {
                    max_width2 -= allowance as isize;
                }
                if chars(&str_repr(&candidate)) as isize > max_width2 {
                    if !current.is_empty() {
                        chunks.push(str_repr(&current));
                    }
                    current = part.clone();
                } else {
                    current = candidate;
                }
            }
            if !current.is_empty() {
                chunks.push(str_repr(&current));
            }
        }
    }
    if chunks.len() == 1 {
        out.push_str(&rep);
        return;
    }
    if level == 1 {
        out.push('(');
    }
    for (i, chunk) in chunks.iter().enumerate() {
        if i > 0 {
            out.push('\n');
            out.push_str(&" ".repeat(indent));
        }
        out.push_str(chunk);
    }
    if level == 1 {
        out.push(')');
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn formats_settings_like_python() {
        let mut items: Vec<(PyValue, PyValue)> =
            crate::consts::default_settings().into_iter().map(|(k, v)| (PyValue::from(k), v)).collect();
        items.push(("user_dir".into(), PyValue::Path("/root/.config/thefuck".into())));
        let expected = "{'alter_history': True,
 'debug': False,
 'env': {'GIT_TRACE': '1', 'LANG': 'C', 'LC_ALL': 'C'},
 'exclude_rules': [],
 'excluded_search_path_prefixes': [],
 'history_limit': None,
 'instant_mode': False,
 'no_colors': False,
 'num_close_matches': 3,
 'priority': {},
 'repeat': False,
 'require_confirmation': True,
 'rules': [<const: All rules enabled>],
 'slow_commands': ['lein', 'react-native', 'gradle', './gradlew', 'vagrant'],
 'user_dir': PosixPath('/root/.config/thefuck'),
 'wait_command': 3,
 'wait_slow_command': 15}";
        if cfg!(unix) {
            assert_eq!(pformat(&PyValue::Dict(items)), expected);
        }
    }

    #[test]
    fn wraps_long_lists_and_strings() {
        let list = PyValue::List((0..30).map(|i| PyValue::from(format!("item{i}"))).collect());
        let out = pformat(&list);
        assert!(out.starts_with("['item0',\n 'item1',"), "{out}");
        let long = PyValue::from("word ".repeat(30));
        let out = pformat(&long);
        assert!(out.starts_with("('word word"), "{out}");
    }
}
