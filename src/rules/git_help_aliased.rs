//! Port of `thefuck/rules/git_help_aliased.py`.

use crate::prelude::*;

fn match_(command: &Command) -> bool {
    git_support(command, |command| command.script.contains("help") && command.output().contains(" is aliased to "))
}

fn get_new_command(command: &Command) -> NewCommand {
    git_support(command, |command| {
        let after_backtick = *pystr::at(&pystr::split_n(command.output(), "`", 2), 2);
        let before_quote = pystr::split_n(after_backtick, "'", 1)[0];
        let aliased = pystr::split_n(before_quote, " ", 1)[0];
        format!("git help {aliased}").into()
    })
}

pub const RULE: RuleDef = RuleDef::new("git_help_aliased", match_, get_new_command);

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::*;

    #[test]
    fn test_match() {
        for (script, output) in [
            ("git help st", "`git st' is aliased to `status'"),
            ("git help ds", "`git ds' is aliased to `diff --staged'"),
        ] {
            assert!(match_(&cmd(script, output)), "{script}");
        }
    }

    #[test]
    fn test_not_match() {
        for (script, output) in [
            ("git help status", "GIT-STATUS(1)...Git Manual...GIT-STATUS(1)"),
            ("git help diff", "GIT-DIFF(1)...Git Manual...GIT-DIFF(1)"),
        ] {
            assert!(!match_(&cmd(script, output)), "{script}");
        }
    }

    #[test]
    fn test_get_new_command() {
        for (script, output, new_command) in [
            ("git help st", "`git st' is aliased to `status'", "git help status"),
            ("git help ds", "`git ds' is aliased to `diff --staged'", "git help diff"),
        ] {
            assert_eq!(get_new_command(&cmd(script, output)), new_command, "{script}");
        }
    }
}
