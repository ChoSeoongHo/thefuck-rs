//! Port of `thefuck/rules/git_remote_seturl_add.py`.

use crate::prelude::*;

fn match_(command: &Command) -> bool {
    git_support(command, |command| {
        command.script.contains("set-url") && command.output().contains("fatal: No such remote")
    })
}

fn get_new_command(command: &Command) -> NewCommand {
    replace_argument(&command.script, "set-url", "add").into()
}

pub const RULE: RuleDef = RuleDef::new("git_remote_seturl_add", match_, get_new_command);

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::*;

    #[test]
    fn test_match() {
        assert!(match_(&cmd("git remote set-url origin url", "fatal: No such remote")));
    }

    #[test]
    fn test_not_match() {
        for (script, output) in [
            ("git remote set-url origin url", ""),
            ("git remote add origin url", ""),
            ("git remote remove origin", ""),
            ("git remote prune origin", ""),
            ("git remote set-branches origin branch", ""),
        ] {
            assert!(!match_(&cmd(script, output)), "{script}");
        }
    }

    #[test]
    fn test_get_new_command() {
        assert_eq!(
            get_new_command(&cmd("git remote set-url origin git@github.com:nvbn/thefuck.git", "")),
            "git remote add origin git@github.com:nvbn/thefuck.git"
        );
    }
}
