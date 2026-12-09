//! Port of `thefuck/rules/git_pull_uncommitted_changes.py`.

use crate::prelude::*;

fn match_(command: &Command) -> bool {
    git_support(command, |command| {
        command.script.contains("pull")
            && (command.output().contains("You have unstaged changes")
                || command.output().contains("contains uncommitted changes"))
    })
}

fn get_new_command(command: &Command) -> NewCommand {
    git_support(command, |_| shell().and_(&["git stash", "git pull", "git stash pop"]).into())
}

pub const RULE: RuleDef = RuleDef::new("git_pull_uncommitted_changes", match_, get_new_command);

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::*;

    const OUTPUT: &str = "error: Cannot pull with rebase: You have unstaged changes.";
    // From the original `test_git_pull_unstaged_changes.py`, which exercises this rule.
    const OUTPUT_UNSTAGED: &str = "error: Cannot pull with rebase: Your index contains uncommitted changes.";

    #[test]
    fn test_match() {
        assert!(match_(&cmd("git pull", OUTPUT)));
        assert!(!match_(&cmd("git pull", "")));
        assert!(!match_(&cmd("ls", OUTPUT)));
    }

    #[test]
    fn test_get_new_command() {
        assert_eq!(get_new_command(&cmd("git pull", OUTPUT)), "git stash && git pull && git stash pop");
    }

    #[test]
    fn test_unstaged_changes_match() {
        assert!(match_(&cmd("git pull", OUTPUT_UNSTAGED)));
        assert!(!match_(&cmd("git pull", "")));
        assert!(!match_(&cmd("ls", OUTPUT_UNSTAGED)));
    }

    #[test]
    fn test_unstaged_changes_get_new_command() {
        assert_eq!(get_new_command(&cmd("git pull", OUTPUT_UNSTAGED)), "git stash && git pull && git stash pop");
    }
}
