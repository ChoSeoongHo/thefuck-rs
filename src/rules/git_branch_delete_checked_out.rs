//! Port of `thefuck/rules/git_branch_delete_checked_out.py`.

use crate::prelude::*;

fn match_(command: &Command) -> bool {
    git_support(command, |command| {
        (command.script.contains("branch -d") || command.script.contains("branch -D"))
            && command.output().contains("error: Cannot delete branch '")
            && command.output().contains("' checked out at '")
    })
}

fn get_new_command(command: &Command) -> NewCommand {
    git_support(command, |command| {
        shell().and_(&["git checkout master", &replace_argument(&command.script, "-d", "-D")]).into()
    })
}

pub const RULE: RuleDef = RuleDef::new("git_branch_delete_checked_out", match_, get_new_command);

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::*;

    const OUTPUT: &str = "error: Cannot delete branch 'foo' checked out at '/bar/foo'";

    #[test]
    fn test_match() {
        for script in ["git branch -d foo", "git branch -D foo"] {
            assert!(match_(&cmd(script, OUTPUT)), "{script}");
        }
    }

    #[test]
    fn test_not_match() {
        for script in ["git branch -d foo", "git branch -D foo"] {
            assert!(!match_(&cmd(script, "Deleted branch foo (was a1b2c3d).")), "{script}");
        }
    }

    #[test]
    fn test_get_new_command() {
        for (script, new_command) in [
            ("git branch -d foo", "git checkout master && git branch -D foo"),
            ("git branch -D foo", "git checkout master && git branch -D foo"),
        ] {
            assert_eq!(get_new_command(&cmd(script, OUTPUT)), new_command, "{script}");
        }
    }
}
