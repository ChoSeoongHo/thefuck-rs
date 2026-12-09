//! Port of `thefuck/rules/git_branch_list.py`.

use crate::prelude::*;

fn match_(command: &Command) -> bool {
    git_support(command, |command| {
        let parts = command.script_parts();
        !parts.is_empty() && pystr::tail(parts, 1) == ["branch", "list"]
    })
}

fn get_new_command(command: &Command) -> NewCommand {
    git_support(command, |_| shell().and_(&["git branch --delete list", "git branch"]).into())
}

pub const RULE: RuleDef = RuleDef::new("git_branch_list", match_, get_new_command);

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::*;

    #[test]
    fn test_match() {
        assert!(match_(&cmd("git branch list", "")));
    }

    #[test]
    fn test_not_match() {
        assert!(!match_(&cmd("", "")));
        assert!(!match_(&cmd("git commit", "")));
        assert!(!match_(&cmd("git branch", "")));
        assert!(!match_(&cmd("git stash list", "")));
    }

    #[test]
    fn test_get_new_command() {
        assert_eq!(
            get_new_command(&cmd("git branch list", "")),
            shell().and_(&["git branch --delete list", "git branch"])
        );
    }
}
