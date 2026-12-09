//! Port of `thefuck/rules/cd_mkdir.py`.

use crate::prelude::*;

fn match_(command: &Command) -> bool {
    sudo_support(command, |command| {
        for_app(command, &["cd"], |command| {
            let output = command.output().to_lowercase();
            command.script.starts_with("cd ")
                && (output.contains("no such file or directory")
                    || output.contains("cd: can't cd to")
                    || output.contains("does not exist"))
        })
    })
}

pub(super) fn get_new_command(command: &Command) -> NewCommand {
    sudo_support(command, |command| {
        let repl = shell().and_(&["mkdir -p \\1", "cd \\1"]);
        pyre::sub(r"^cd (.*)", &repl, &command.script).into()
    })
}

pub const RULE: RuleDef = RuleDef::new("cd_mkdir", match_, get_new_command);

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::*;

    #[test]
    fn test_match() {
        for command in [
            cmd("cd foo", "cd: foo: No such file or directory"),
            cmd("cd foo/bar/baz", "cd: foo: No such file or directory"),
            cmd("cd foo/bar/baz", "cd: can't cd to foo/bar/baz"),
            cmd("cd /foo/bar/", "cd: The directory \"/foo/bar/\" does not exist"),
        ] {
            assert!(match_(&command), "{}", command.script);
        }
    }

    #[test]
    fn test_not_match() {
        for command in [cmd("cd foo", ""), cmd("", "")] {
            assert!(!match_(&command), "{}", command.script);
        }
    }

    #[test]
    fn test_get_new_command() {
        for (command, new_command) in [
            (cmd("cd foo", ""), "mkdir -p foo && cd foo"),
            (cmd("cd foo/bar/baz", ""), "mkdir -p foo/bar/baz && cd foo/bar/baz"),
        ] {
            assert_eq!(get_new_command(&command), new_command, "{}", command.script);
        }
    }

    #[test]
    fn sudo_is_kept() {
        assert_eq!(get_new_command(&cmd("sudo cd foo", "")), "sudo mkdir -p foo && cd foo");
    }
}
