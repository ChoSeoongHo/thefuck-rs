//! Port of `thefuck/rules/git_diff_no_index.py`.

use crate::prelude::*;

fn match_(command: &Command) -> bool {
    git_support(command, |command| {
        let files = pystr::tail(command.script_parts(), 2).iter().filter(|arg| !arg.starts_with('-')).count();
        command.script.contains("diff") && !command.script.contains("--no-index") && files == 2
    })
}

fn get_new_command(command: &Command) -> NewCommand {
    git_support(command, |command| replace_argument(&command.script, "diff", "diff --no-index").into())
}

pub const RULE: RuleDef = RuleDef::new("git_diff_no_index", match_, get_new_command);

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::*;

    #[test]
    fn test_match() {
        assert!(match_(&cmd("git diff foo bar", "")));
    }

    #[test]
    fn test_not_match() {
        for script in ["git diff --no-index foo bar", "git diff foo", "git diff foo bar baz"] {
            assert!(!match_(&cmd(script, "")), "{script}");
        }
    }

    #[test]
    fn test_get_new_command() {
        assert_eq!(get_new_command(&cmd("git diff foo bar", "")), "git diff --no-index foo bar");
    }
}
