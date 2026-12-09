//! Port of `thefuck/rules/git_clone_git_clone.py`.

use crate::prelude::*;

fn match_(command: &Command) -> bool {
    git_support(command, |command| {
        command.script.contains(" git clone ") && command.output().contains("fatal: Too many arguments.")
    })
}

fn get_new_command(command: &Command) -> NewCommand {
    git_support(command, |command| command.script.replacen(" git clone ", " ", 1).into())
}

pub const RULE: RuleDef = RuleDef::new("git_clone_git_clone", match_, get_new_command);

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::*;

    const OUTPUT_CLEAN: &str = "\nfatal: Too many arguments.\n\nusage: git clone [<options>] [--] <repo> [<dir>]\n";

    #[test]
    fn test_match() {
        assert!(match_(&cmd("git clone git clone foo", OUTPUT_CLEAN)));
    }

    #[test]
    fn test_not_match() {
        assert!(!match_(&cmd("", "")));
        assert!(!match_(&cmd("git branch", "")));
        assert!(!match_(&cmd("git clone foo", "")));
        assert!(!match_(&cmd("git clone foo bar baz", OUTPUT_CLEAN)));
    }

    #[test]
    fn test_get_new_command() {
        assert_eq!(get_new_command(&cmd("git clone git clone foo", OUTPUT_CLEAN)), "git clone foo");
    }
}
