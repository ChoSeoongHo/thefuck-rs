//! Port of `thefuck/rules/git_branch_delete.py`.

use crate::prelude::*;

fn match_(command: &Command) -> bool {
    git_support(command, |command| {
        command.script.contains("branch -d") && command.output().contains("If you are sure you want to delete it")
    })
}

fn get_new_command(command: &Command) -> NewCommand {
    git_support(command, |command| replace_argument(&command.script, "-d", "-D").into())
}

pub const RULE: RuleDef = RuleDef::new("git_branch_delete", match_, get_new_command);

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::*;

    const OUTPUT: &str = "error: The branch 'branch' is not fully merged.\nIf you are sure you want to delete it, run 'git branch -D branch'.\n\n";

    #[test]
    fn test_match() {
        assert!(match_(&cmd("git branch -d branch", OUTPUT)));
        assert!(!match_(&cmd("git branch -d branch", "")));
        assert!(!match_(&cmd("ls", OUTPUT)));
    }

    #[test]
    fn test_get_new_command() {
        assert_eq!(get_new_command(&cmd("git branch -d branch", OUTPUT)), "git branch -D branch");
    }
}
