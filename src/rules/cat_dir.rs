//! Port of `thefuck/rules/cat_dir.py`.

use crate::prelude::*;

fn match_(command: &Command) -> bool {
    for_app_at_least(command, &["cat"], 1, |command| {
        command.output().starts_with("cat: ") && os::is_dir(pystr::at(command.script_parts(), 1))
    })
}

fn get_new_command(command: &Command) -> NewCommand {
    command.script.replacen("cat", "ls", 1).into()
}

pub const RULE: RuleDef = RuleDef::new("cat_dir", match_, get_new_command);

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::*;

    #[test]
    fn test_match() {
        mock_is_dir(|_| true);
        for command in [
            cmd("cat foo", "cat: foo: Is a directory\n"),
            cmd("cat /foo/bar/", "cat: /foo/bar/: Is a directory\n"),
            cmd("cat cat/", "cat: cat/: Is a directory\n"),
        ] {
            assert!(match_(&command), "{}", command.script);
        }
    }

    #[test]
    fn test_not_match() {
        mock_is_dir(|_| false);
        for command in
            [cmd("cat foo", "foo bar baz"), cmd("cat foo bar", "foo bar baz"), cmd("notcat foo bar", "some output")]
        {
            assert!(!match_(&command), "{}", command.script);
        }
    }

    #[test]
    fn test_get_new_command() {
        mock_is_dir(|_| true);
        for (command, new_command) in [
            (cmd("cat foo", "cat: foo: Is a directory\n"), "ls foo"),
            (cmd("cat /foo/bar/", "cat: /foo/bar/: Is a directory\n"), "ls /foo/bar/"),
            (cmd("cat cat", "cat: cat: Is a directory\n"), "ls cat"),
        ] {
            assert_eq!(get_new_command(&command), new_command, "{}", command.script);
        }
    }

    #[test]
    fn plain_file_is_not_a_directory() {
        let dir = TempDir::new();
        mock_cwd(&dir.path());
        std::fs::write(dir.join("file"), "x").unwrap();
        assert!(!match_(&cmd("cat file", "cat: file: Is a directory\n")));
    }
}
