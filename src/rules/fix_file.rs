//! Port of `thefuck/rules/fix_file.py`.

use crate::prelude::*;
use crate::utils::memoize;

// order is important: only the first match is considered
const PATTERNS: &[&str] = &[
    // js, node:
    "^    at {file}:{line}:{col}",
    // cargo:
    "^   {file}:{line}:{col}",
    // python, thefuck:
    "^  File \"{file}\", line {line}",
    // awk:
    "^awk: {file}:{line}:",
    // git
    "^fatal: bad config file line {line} in {file}",
    // llc:
    "^llc: {file}:{line}:{col}:",
    // lua:
    "^lua: {file}:{line}:",
    // fish:
    "^{file} \\(line {line}\\):",
    // bash, sh, ssh:
    "^{file}: line {line}: ",
    // cargo, clang, gcc, go, pep8, rustc:
    "^{file}:{line}:{col}",
    // ghc, make, ruby, zsh:
    "^{file}:{line}:",
    // perl:
    "at {file} line {line}",
];

/// The named groups of a successful `_search`; `col` is `Some` only for patterns that have it.
#[derive(Clone)]
struct FileMatch {
    file: String,
    line: String,
    col: Option<String>,
}

fn make_pattern(pattern: &str) -> String {
    pattern
        .replace("{file}", "(?P<file>[^:\n]+)")
        .replace("{line}", "(?P<line>[0-9]+)")
        .replace("{col}", "(?P<col>[0-9]+)")
}

fn search(output: &str) -> Option<FileMatch> {
    memoize("fix_file._search", output, || {
        for pattern in PATTERNS {
            if let Some(m) = pyre::search_flags(&make_pattern(pattern), output, pyre::MULTILINE) {
                let file = m.name("file").expect("file group participates");
                if os::is_file(file) {
                    return Some(FileMatch {
                        file: file.to_string(),
                        line: m.name("line").expect("line group participates").to_string(),
                        col: pattern
                            .contains("{col}")
                            .then(|| m.name("col").expect("col group participates").to_string()),
                    });
                }
            }
        }
        None
    })
}

fn match_(command: &Command) -> bool {
    if !os::environ_contains("EDITOR") {
        return false;
    }

    search(command.output()).is_some()
}

/// `str.format(**kwargs)` for the user supplied `fixlinecmd`/`fixcolcmd` templates.
fn py_format(template: &str, kwargs: &[(&str, &str)]) -> String {
    let chars: Vec<char> = template.chars().collect();
    let mut out = String::new();
    let mut i = 0;
    while i < chars.len() {
        match chars[i] {
            '{' if chars.get(i + 1) == Some(&'{') => {
                out.push('{');
                i += 2;
            }
            '}' if chars.get(i + 1) == Some(&'}') => {
                out.push('}');
                i += 2;
            }
            '}' => panic!("ValueError: Single '}}' encountered in format string"),
            '{' => {
                let Some(close) = chars[i + 1..].iter().position(|&c| c == '}') else {
                    panic!("ValueError: expected '}}' before end of string");
                };
                let field: String = chars[i + 1..i + 1 + close].iter().collect();
                let name = field.split(['!', ':']).next().unwrap_or("");
                let rest = &field[name.len()..];
                if name.is_empty() || name.chars().all(|c| c.is_ascii_digit()) {
                    let index = if name.is_empty() { "0" } else { name };
                    panic!("IndexError: Replacement index {index} out of range for positional args tuple");
                }
                let Some((_, value)) = kwargs.iter().find(|(key, _)| *key == name) else {
                    panic!("KeyError: '{name}'");
                };
                if !(rest.is_empty() || rest == "!s" || rest == ":" || rest == "!s:") {
                    panic!("ValueError: unsupported format field {{{field}}}");
                }
                out.push_str(value);
                i += close + 2;
            }
            c => {
                out.push(c);
                i += 1;
            }
        }
    }
    out
}

fn setting_template(key: &str) -> String {
    let settings = settings();
    let settings = settings.borrow();
    match settings.get(key) {
        Some(PyValue::Str(s)) => s.clone(),
        other => {
            panic!("AttributeError: '{}' object has no attribute 'format'", other.map_or("NoneType", py_type_name))
        }
    }
}

fn py_type_name(value: &PyValue) -> &'static str {
    match value {
        PyValue::None => "NoneType",
        PyValue::Bool(_) => "bool",
        PyValue::Int(_) => "int",
        PyValue::Float(_) => "float",
        PyValue::Str(_) => "str",
        PyValue::List(_) => "list",
        PyValue::Tuple(_) => "tuple",
        PyValue::Dict(_) => "dict",
        PyValue::AllEnabled => "object",
        PyValue::Path(_) => crate::pyvalue::path_class(),
    }
}

fn get_new_command(command: &Command) -> NewCommand {
    default_settings(&[("fixlinecmd", "{editor} {file} +{line}".into()), ("fixcolcmd", PyValue::None)]);
    let m = search(command.output());

    // Note: there does not seem to be a standard for columns, so they are just
    // ignored by default
    let fixcolcmd = settings().borrow().get("fixcolcmd").cloned();
    let use_col = match &fixcolcmd {
        Some(value) if value.truthy() => {
            let Some(m) = &m else { panic!("AttributeError: 'NoneType' object has no attribute 'groupdict'") };
            m.col.is_some()
        }
        _ => false,
    };
    let editor_call = if use_col {
        let template = match fixcolcmd {
            Some(PyValue::Str(s)) => s,
            other => panic!(
                "AttributeError: '{}' object has no attribute 'format'",
                other.as_ref().map_or("NoneType", py_type_name)
            ),
        };
        let editor = os::environ_get("EDITOR").unwrap_or_else(|| panic!("KeyError: 'EDITOR'"));
        let m = m.expect("checked above");
        py_format(
            &template,
            &[("editor", &editor), ("file", &m.file), ("line", &m.line), ("col", m.col.as_deref().unwrap_or(""))],
        )
    } else {
        let template = setting_template("fixlinecmd");
        let editor = os::environ_get("EDITOR").unwrap_or_else(|| panic!("KeyError: 'EDITOR'"));
        let Some(m) = m else { panic!("AttributeError: 'NoneType' object has no attribute 'group'") };
        py_format(&template, &[("editor", &editor), ("file", &m.file), ("line", &m.line)])
    };

    shell().and_(&[&editor_call, &command.script]).into()
}

pub const RULE: RuleDef = RuleDef::new("fix_file", match_, get_new_command);

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::*;
    use crate::utils::set_memoize_disabled;

    const TESTS: &[(&str, &str, &str, Option<&str>, &str)] = &[
        (
            r#"gcc a.c"#,
            r#"a.c"#,
            r#"3"#,
            Some("1"),
            r#"
a.c: In function 'main':
a.c:3:1: error: expected expression before '}' token
 }
  ^
"#,
        ),
        (
            r#"clang a.c"#,
            r#"a.c"#,
            r#"3"#,
            Some("1"),
            r#"
a.c:3:1: error: expected expression
}
^
"#,
        ),
        (
            r#"perl a.pl"#,
            r#"a.pl"#,
            r#"3"#,
            None,
            r#"
syntax error at a.pl line 3, at EOF
Execution of a.pl aborted due to compilation errors.
"#,
        ),
        (
            r#"perl a.pl"#,
            r#"a.pl"#,
            r#"2"#,
            None,
            r#"
Search pattern not terminated at a.pl line 2.
"#,
        ),
        (
            r#"sh a.sh"#,
            r#"a.sh"#,
            r#"2"#,
            None,
            r#"
a.sh: line 2: foo: command not found
"#,
        ),
        (
            r#"zsh a.sh"#,
            r#"a.sh"#,
            r#"2"#,
            None,
            r#"
a.sh:2: command not found: foo
"#,
        ),
        (
            r#"bash a.sh"#,
            r#"a.sh"#,
            r#"2"#,
            None,
            r#"
a.sh: line 2: foo: command not found
"#,
        ),
        (
            r#"rustc a.rs"#,
            r#"a.rs"#,
            r#"2"#,
            Some("5"),
            r#"
a.rs:2:5: 2:6 error: unexpected token: `+`
a.rs:2     +
           ^
"#,
        ),
        (
            r#"cargo build"#,
            r#"src/lib.rs"#,
            r#"3"#,
            Some("5"),
            r#"
   Compiling test v0.1.0 (file:///tmp/fix-error/test)
   src/lib.rs:3:5: 3:6 error: unexpected token: `+`
   src/lib.rs:3     +
                    ^
Could not compile `test`.

To learn more, run the command again with --verbose.
"#,
        ),
        (
            r#"python a.py"#,
            r#"a.py"#,
            r#"2"#,
            None,
            r#"
  File "a.py", line 2
      +
          ^
SyntaxError: invalid syntax
"#,
        ),
        (
            r#"python a.py"#,
            r#"a.py"#,
            r#"8"#,
            None,
            r#"
Traceback (most recent call last):
  File "a.py", line 8, in <module>
    match("foo")
  File "a.py", line 5, in match
    m = re.search(None, command)
  File "/usr/lib/python3.4/re.py", line 170, in search
    return _compile(pattern, flags).search(string)
  File "/usr/lib/python3.4/re.py", line 293, in _compile
    raise TypeError("first argument must be string or compiled pattern")
TypeError: first argument must be string or compiled pattern
"#,
        ),
        (
            r#"python café.py"#,
            r#"café.py"#,
            r#"8"#,
            None,
            r#"
Traceback (most recent call last):
  File "café.py", line 8, in <module>
    match("foo")
  File "café.py", line 5, in match
    m = re.search(None, command)
  File "/usr/lib/python3.4/re.py", line 170, in search
    return _compile(pattern, flags).search(string)
  File "/usr/lib/python3.4/re.py", line 293, in _compile
    raise TypeError("first argument must be string or compiled pattern")
TypeError: first argument must be string or compiled pattern
"#,
        ),
        (
            r#"ruby a.rb"#,
            r#"a.rb"#,
            r#"3"#,
            None,
            r#"
a.rb:3: syntax error, unexpected keyword_end
"#,
        ),
        (
            r#"lua a.lua"#,
            r#"a.lua"#,
            r#"2"#,
            None,
            r#"
lua: a.lua:2: unexpected symbol near '+'
"#,
        ),
        (
            r#"fish a.sh"#,
            r#"/tmp/fix-error/a.sh"#,
            r#"2"#,
            None,
            r#"
fish: Unknown command 'foo'
/tmp/fix-error/a.sh (line 2): foo
                              ^
"#,
        ),
        (
            r#"./a"#,
            r#"./a"#,
            r#"2"#,
            None,
            r#"
awk: ./a:2: BEGIN { print "Hello, world!" + }
awk: ./a:2:                                 ^ syntax error
"#,
        ),
        (
            r#"llc a.ll"#,
            r#"a.ll"#,
            r#"1"#,
            Some("2"),
            r#"
llc: a.ll:1:2: error: expected top-level entity
+
^
"#,
        ),
        (
            r#"go build a.go"#,
            r#"a.go"#,
            r#"1"#,
            Some("2"),
            r#"
can't load package:
a.go:1:2: expected 'package', found '+'
"#,
        ),
        (
            r#"make"#,
            r#"Makefile"#,
            r#"2"#,
            None,
            r#"
bidule
make: bidule: Command not found
Makefile:2: recipe for target 'target' failed
make: *** [target] Error 127
"#,
        ),
        (
            r#"git st"#,
            r#"/home/martin/.config/git/config"#,
            r#"1"#,
            None,
            r#"
fatal: bad config file line 1 in /home/martin/.config/git/config
"#,
        ),
        (
            r#"node fuck.js asdf qwer"#,
            r#"/Users/pablo/Workspace/barebones/fuck.js"#,
            r#"2"#,
            Some("5"),
            r#"
/Users/pablo/Workspace/barebones/fuck.js:2
conole.log(arg);  // this should read console.log(arg);
^
ReferenceError: conole is not defined
    at /Users/pablo/Workspace/barebones/fuck.js:2:5
    at Array.forEach (native)
    at Object.<anonymous> (/Users/pablo/Workspace/barebones/fuck.js:1:85)
    at Module._compile (module.js:460:26)
    at Object.Module._extensions..js (module.js:478:10)
    at Module.load (module.js:355:32)
    at Function.Module._load (module.js:310:12)
    at Function.Module.runMain (module.js:501:10)
    at startup (node.js:129:16)
    at node.js:814:3
"#,
        ),
        (
            r#"pep8"#,
            r#"./tests/rules/test_systemctl.py"#,
            r#"17"#,
            Some("80"),
            r#"
./tests/rules/test_systemctl.py:17:80: E501 line too long (93 > 79 characters)
./tests/rules/test_systemctl.py:18:80: E501 line too long (103 > 79 characters)
./tests/rules/test_whois.py:20:80: E501 line too long (89 > 79 characters)
./tests/rules/test_whois.py:22:80: E501 line too long (83 > 79 characters)
"#,
        ),
        (
            r#"pytest"#,
            r#"/home/thefuck/tests/rules/test_fix_file.py"#,
            r#"218"#,
            None,
            r#"
monkeypatch = <_pytest.monkeypatch.monkeypatch object at 0x7fdb76a25b38>
test = ('fish a.sh', '/tmp/fix-error/a.sh', 2, None, '', "\nfish: Unknown command 'foo'\n/tmp/fix-error/a.sh (line 2): foo\n                              ^\n")

    @pytest.mark.parametrize('test', tests)
    @pytest.mark.usefixtures('no_memoize')
    def test_get_new_command(monkeypatch, test):
>       mocker.patch('os.path.isfile', return_value=True)
E       NameError: name 'mocker' is not defined

/home/thefuck/tests/rules/test_fix_file.py:218: NameError
"#,
        ),
    ];
    #[test]
    fn test_match() {
        for (_script, _file, _line, _col, output) in TESTS {
            set_memoize_disabled(true);
            mock_is_file(|_| true);
            set_env("EDITOR", "dummy_editor");
            assert!(match_(&cmd("", output)), "{output}");
        }
    }

    #[test]
    fn test_no_editor() {
        for (_script, _file, _line, _col, output) in TESTS {
            set_memoize_disabled(true);
            mock_is_file(|_| true);
            unset_env("EDITOR");
            assert!(!match_(&cmd("", output)), "{output}");
        }
    }

    #[test]
    fn test_not_file() {
        for (_script, _file, _line, _col, output) in TESTS {
            set_memoize_disabled(true);
            mock_is_file(|_| false);
            set_env("EDITOR", "dummy_editor");
            assert!(!match_(&cmd("", output)), "{output}");
        }
    }

    #[test]
    fn test_get_new_command() {
        for (script, file, line, _col, output) in TESTS {
            set_memoize_disabled(true);
            mock_is_file(|_| true);
            set_env("EDITOR", "dummy_editor");
            assert_eq!(
                get_new_command(&cmd(script, output)),
                format!("dummy_editor {file} +{line} && {script}"),
                "{script}"
            );
        }
    }

    #[test]
    fn test_get_new_command_with_settings() {
        for (script, file, line, col, output) in TESTS {
            set_memoize_disabled(true);
            mock_is_file(|_| true);
            set_env("EDITOR", "dummy_editor");
            settings().borrow_mut().set("fixcolcmd", "{editor} {file} +{line}:{col}");

            let command = cmd(script, output);
            match col {
                Some(col) => assert_eq!(
                    get_new_command(&command),
                    format!("dummy_editor {file} +{line}:{col} && {script}"),
                    "{script}"
                ),
                None => {
                    assert_eq!(
                        get_new_command(&command),
                        format!("dummy_editor {file} +{line} && {script}"),
                        "{script}"
                    )
                }
            }
        }
    }

    #[test]
    fn test_py_format() {
        assert_eq!(py_format("{{x}} {editor}", &[("editor", "vi")]), "{x} vi");
    }
}
