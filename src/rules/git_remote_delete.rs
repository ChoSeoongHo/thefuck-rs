//! Port of `thefuck/rules/git_remote_delete.py`.

use crate::prelude::*;

fn match_(command: &Command) -> bool {
    git_support(command, |command| command.script.contains("remote delete"))
}

fn get_new_command(command: &Command) -> NewCommand {
    git_support(command, |command| pyre::sub_count("delete", "remove", &command.script, 1).into())
}

pub const RULE: RuleDef = RuleDef::new("git_remote_delete", match_, get_new_command);

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::*;

    #[test]
    fn test_match() {
        assert!(match_(&cmd("git remote delete foo", "")));
    }

    #[test]
    fn test_not_match() {
        for script in ["git remote remove foo", "git remote add foo", "git commit"] {
            assert!(!match_(&cmd(script, "")), "{script}");
        }
    }

    #[test]
    fn test_get_new_command() {
        for (script, new_command) in [
            ("git remote delete foo", "git remote remove foo"),
            ("git remote delete delete", "git remote remove delete"),
        ] {
            assert_eq!(get_new_command(&cmd(script, "")), new_command, "{script}");
        }
    }
}
