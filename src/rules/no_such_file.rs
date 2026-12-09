//! Port of `thefuck/rules/no_such_file.py`.

use crate::prelude::*;

const PATTERNS: [&str; 4] = [
    r"mv: cannot move '[^']*' to '([^']*)': No such file or directory",
    r"mv: cannot move '[^']*' to '([^']*)': Not a directory",
    r"cp: cannot create regular file '([^']*)': No such file or directory",
    r"cp: cannot create regular file '([^']*)': Not a directory",
];

fn match_(command: &Command) -> bool {
    PATTERNS.iter().any(|pattern| pyre::search(pattern, command.output()).is_some())
}

fn get_new_command(command: &Command) -> NewCommand {
    for pattern in PATTERNS {
        let found = pyre::findall(pattern, command.output());
        if let Some(file) = found.first() {
            // `file[0:file.rfind('/')]`: a missing '/' gives -1, i.e. drops the last character.
            let end = file.chars().enumerate().filter(|(_, c)| *c == '/').last().map_or(-1, |(i, _)| i as isize);
            let dir = pystr::slice(file, Some(0), Some(end));
            return shell().and_(&[&format!("mkdir -p {dir}"), &command.script]).into();
        }
    }
    panic!("TypeError: get_new_command returned None")
}

pub const RULE: RuleDef = RuleDef::new("no_such_file", match_, get_new_command);

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::*;

    #[test]
    fn test_match() {
        for command in [
            cmd("mv foo bar/foo", "mv: cannot move 'foo' to 'bar/foo': No such file or directory"),
            cmd("mv foo bar/", "mv: cannot move 'foo' to 'bar/': No such file or directory"),
        ] {
            assert!(match_(&command), "{}", command.script);
        }
    }

    #[test]
    fn test_not_match() {
        for command in [cmd("mv foo bar/", ""), cmd("mv foo bar/foo", "mv: permission denied")] {
            assert!(!match_(&command), "{}", command.script);
        }
    }

    #[test]
    fn test_get_new_command() {
        for (command, new_command) in [
            (
                cmd("mv foo bar/foo", "mv: cannot move 'foo' to 'bar/foo': No such file or directory"),
                "mkdir -p bar && mv foo bar/foo",
            ),
            (
                cmd("mv foo bar/", "mv: cannot move 'foo' to 'bar/': No such file or directory"),
                "mkdir -p bar && mv foo bar/",
            ),
        ] {
            assert_eq!(get_new_command(&command), new_command, "{}", command.script);
        }
    }
}
