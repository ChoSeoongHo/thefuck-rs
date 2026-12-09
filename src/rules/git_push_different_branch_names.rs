//! Port of `thefuck/rules/git_push_different_branch_names.py`.

use crate::prelude::*;

fn match_(command: &Command) -> bool {
    git_support(command, |command| {
        command.script.contains("push")
            && command.output().contains("The upstream branch of your current branch does not match")
    })
}

fn get_new_command(command: &Command) -> NewCommand {
    git_support(command, |command| {
        pystr::at(&pyre::findall_flags(r"^ +(git push [^\s]+ [^\s]+)", command.output(), pyre::MULTILINE), 0)
            .clone()
            .into()
    })
}

pub const RULE: RuleDef = RuleDef::new("git_push_different_branch_names", match_, get_new_command);

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::*;

    fn error_msg(localbranch: &str, remotebranch: &str) -> String {
        format!(
            "fatal: The upstream branch of your current branch does not match
the name of your current branch.  To push to the upstream branch
on the remote, use

    git push origin HEAD:{remotebranch}

To push to the branch of the same name on the remote, use

    git push origin {localbranch}

To choose either option permanently, see push.default in 'git help config'.
"
        )
    }

    #[test]
    fn test_match() {
        assert!(match_(&cmd("git push", &error_msg("foo", "bar"))));
    }

    #[test]
    fn test_not_match() {
        for (script, output) in
            [("vim", String::new()), ("git status", error_msg("foo", "bar")), ("git push", String::new())]
        {
            assert!(!match_(&cmd(script, &output)), "{script}");
        }
    }

    #[test]
    fn test_get_new_command() {
        assert_eq!(get_new_command(&cmd("git push", &error_msg("foo", "bar"))), "git push origin HEAD:bar");
    }
}
