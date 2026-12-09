//! Port of `thefuck/rules/path_from_history.py`.

use crate::prelude::*;
use crate::utils::get_valid_history_without_current;

const PATTERNS: [&str; 4] = [
    r"no such file or directory: (.*)$",
    r"cannot access '(.*)': No such file or directory",
    r": (.*): No such file or directory",
    r"can't cd to (.*)$",
];

fn get_destination(command: &Command) -> Option<String> {
    memoize("rules.path_from_history._get_destination", &format!("{command:?}"), || {
        for pattern in PATTERNS {
            let found = pyre::findall(pattern, command.output());
            if let Some(first) = found.first()
                && command.script_parts().contains(first)
            {
                return Some(first.clone());
            }
        }
        None
    })
}

fn match_(command: &Command) -> bool {
    get_destination(command).is_some_and(|d| !d.is_empty())
}

fn get_all_absolute_paths_from_history(command: &Command) -> Vec<String> {
    // `Counter.most_common()`: descending count, ties keep first-seen order.
    let mut counter: Vec<(String, usize)> = Vec::new();

    for line in get_valid_history_without_current(command) {
        let splitted = shell().split_command(&line);

        for param in pystr::tail(&splitted, 1) {
            if param.starts_with('/') || param.starts_with('~') {
                let param = if param.ends_with('/') { pystr::slice(param, None, Some(-1)) } else { param.clone() };
                match counter.iter_mut().find(|(p, _)| *p == param) {
                    Some(entry) => entry.1 += 1,
                    None => counter.push((param, 1)),
                }
            }
        }
    }

    counter.sort_by_key(|a| std::cmp::Reverse(a.1));
    counter.into_iter().map(|(path, _)| path).collect()
}

/// `Path(path).expanduser().exists()`
fn expanded_path_exists(path: &str) -> bool {
    let path = crate::conf::path_str(&[path]);
    let expanded = os::expanduser(&path);
    if path.starts_with('~') && expanded.starts_with('~') {
        panic!("RuntimeError: Could not determine home directory.");
    }
    os::exists(&expanded)
}

fn get_new_command(command: &Command) -> NewCommand {
    let destination = get_destination(command);
    let paths = get_all_absolute_paths_from_history(command);

    paths
        .iter()
        .filter(|path| {
            path.ends_with(
                destination.as_deref().unwrap_or_else(|| {
                    panic!("TypeError: endswith first arg must be str or a tuple of str, not NoneType")
                }),
            ) && expanded_path_exists(path)
        })
        .map(|path| replace_argument(&command.script, destination.as_deref().unwrap_or_default(), path))
        .collect::<Vec<_>>()
        .into()
}

pub const RULE: RuleDef = RuleDef { priority: 800, ..RuleDef::new("path_from_history", match_, get_new_command) };

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::*;

    fn setup() {
        // Windows has no passwd fallback for `~`.
        set_env("HOME", "/home/test");
        set_env("USERPROFILE", "/home/test");
        mock_valid_history(&["cd /opt/java", "ls ~/work/project/"]);
        mock_exists(|_| true);
    }

    #[test]
    fn test_match() {
        setup();
        for (script, output) in
            [("ls project", "no such file or directory: project"), ("cd project", "can't cd to project")]
        {
            assert!(match_(&cmd(script, output)), "{script}");
        }
    }

    #[test]
    fn test_not_match() {
        setup();
        for (script, output) in [("myapp cats", "no such file or directory: project"), ("cd project", "")] {
            assert!(!match_(&cmd(script, output)), "{script}");
        }
    }

    #[test]
    fn test_get_new_command() {
        setup();
        for (script, output, result) in [
            ("ls project", "no such file or directory: project", "ls ~/work/project"),
            ("cd java", "can't cd to java", "cd /opt/java"),
        ] {
            let new_command = get_new_command(&cmd(script, output)).into_vec();
            assert_eq!(new_command[0], result, "{script}");
        }
    }
}
