//! Port of `thefuck/rules/git_rebase_no_changes.py`.

use crate::prelude::*;

fn match_(command: &Command) -> bool {
    git_support(command, |command| {
        let parts = command.script_parts();
        ["rebase", "--continue"].iter().all(|w| parts.iter().any(|p| p == w))
            && command.output().contains("No changes - did you forget to use 'git add'?")
    })
}

fn get_new_command(_command: &Command) -> NewCommand {
    "git rebase --skip".into()
}

pub const RULE: RuleDef = RuleDef::new("git_rebase_no_changes", match_, get_new_command);

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::*;

    const OUTPUT: &str = "Applying: Test commit
No changes - did you forget to use 'git add'?
If there is nothing left to stage, chances are that something else
already introduced the same changes; you might want to skip this patch.

When you have resolved this problem, run \"git rebase --continue\".
If you prefer to skip this patch, run \"git rebase --skip\" instead.
To check out the original branch and stop rebasing, run \"git rebase --abort\".

";

    #[test]
    fn test_match() {
        assert!(match_(&cmd("git rebase --continue", OUTPUT)));
        assert!(!match_(&cmd("git rebase --continue", "")));
        assert!(!match_(&cmd("git rebase --skip", "")));
    }

    #[test]
    fn test_get_new_command() {
        assert_eq!(get_new_command(&cmd("git rebase --continue", OUTPUT)), "git rebase --skip");
    }
}
