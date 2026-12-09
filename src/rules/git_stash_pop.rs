//! Port of `thefuck/rules/git_stash_pop.py`.

use crate::prelude::*;

fn match_(command: &Command) -> bool {
    git_support(command, |command| {
        command.script.contains("stash")
            && command.script.contains("pop")
            && command.output().contains("Your local changes to the following files would be overwritten by merge")
    })
}

fn get_new_command(command: &Command) -> NewCommand {
    git_support(command, |_| shell().and_(&["git add --update", "git stash pop", "git reset ."]).into())
}

// make it come before the other applicable rules
pub const RULE: RuleDef = RuleDef { priority: 900, ..RuleDef::new("git_stash_pop", match_, get_new_command) };

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::*;

    const OUTPUT: &str = "error: Your local changes to the following files would be overwritten by merge:";

    #[test]
    fn test_match() {
        assert!(match_(&cmd("git stash pop", OUTPUT)));
        assert!(!match_(&cmd("git stash", "")));
    }

    #[test]
    fn test_get_new_command() {
        assert_eq!(get_new_command(&cmd("git stash pop", OUTPUT)), "git add --update && git stash pop && git reset .");
    }

    #[test]
    fn test_priority() {
        assert_eq!(RULE.priority, 900);
    }
}
