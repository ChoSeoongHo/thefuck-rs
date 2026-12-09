//! Port of `thefuck/rules/git_commit_amend.py`.

use crate::prelude::*;

fn match_(command: &Command) -> bool {
    git_support(command, |command| command.script_parts().iter().any(|p| p == "commit"))
}

fn get_new_command(command: &Command) -> NewCommand {
    git_support(command, |_| "git commit --amend".into())
}

pub const RULE: RuleDef = RuleDef::new("git_commit_amend", match_, get_new_command);

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::*;

    #[test]
    fn test_match() {
        for (script, output) in [("git commit -m \"test\"", "test output"), ("git commit", "")] {
            assert!(match_(&cmd(script, output)), "{script}");
        }
    }

    #[test]
    fn test_not_match() {
        for script in ["git branch foo", "git checkout feature/test_commit", "git push"] {
            assert!(!match_(&cmd(script, "")), "{script}");
        }
    }

    #[test]
    fn test_get_new_command() {
        for script in ["git commit -m \"test commit\"", "git commit"] {
            assert_eq!(get_new_command(&cmd(script, "")), "git commit --amend", "{script}");
        }
    }
}
