//! Port of `thefuck/rules/git_diff_staged.py`.

use crate::prelude::*;

fn match_(command: &Command) -> bool {
    git_support(command, |command| command.script.contains("diff") && !command.script.contains("--staged"))
}

fn get_new_command(command: &Command) -> NewCommand {
    git_support(command, |command| replace_argument(&command.script, "diff", "diff --staged").into())
}

pub const RULE: RuleDef = RuleDef::new("git_diff_staged", match_, get_new_command);

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::*;

    #[test]
    fn test_match() {
        for script in ["git diff foo", "git diff"] {
            assert!(match_(&cmd(script, "")), "{script}");
        }
    }

    #[test]
    fn test_not_match() {
        for script in ["git diff --staged", "git tag", "git branch", "git log"] {
            assert!(!match_(&cmd(script, "")), "{script}");
        }
    }

    #[test]
    fn test_get_new_command() {
        for (script, new_command) in [("git diff", "git diff --staged"), ("git diff foo", "git diff --staged foo")] {
            assert_eq!(get_new_command(&cmd(script, "")), new_command, "{script}");
        }
    }
}
