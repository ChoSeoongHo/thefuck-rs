//! Port of `thefuck/rules/git_stash.py`.

use crate::prelude::*;

fn match_(command: &Command) -> bool {
    git_support(command, |command| {
        // catches "Please commit or stash them" and "Please, commit your changes or
        // stash them before you can switch branches."
        command.output().contains("or stash them")
    })
}

fn get_new_command(command: &Command) -> NewCommand {
    git_support(command, |command| shell().and_(&["git stash", &command.script]).into())
}

pub const RULE: RuleDef = RuleDef::new("git_stash", match_, get_new_command);

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::*;

    const CHERRY_PICK_ERROR: &str = "error: Your local changes would be overwritten by cherry-pick.\nhint: Commit your changes or stash them to proceed.\nfatal: cherry-pick failed";
    const REBASE_ERROR: &str = "Cannot rebase: Your index contains uncommitted changes.\nPlease commit or stash them.";

    #[test]
    fn test_match() {
        for (script, output) in [("git cherry-pick a1b2c3d", CHERRY_PICK_ERROR), ("git rebase -i HEAD~7", REBASE_ERROR)]
        {
            assert!(match_(&cmd(script, output)), "{script}");
        }
    }

    #[test]
    fn test_not_match() {
        for script in ["git cherry-pick a1b2c3d", "git rebase -i HEAD~7"] {
            assert!(!match_(&cmd(script, "")), "{script}");
        }
    }

    #[test]
    fn test_get_new_command() {
        for (script, output, new_command) in [
            ("git cherry-pick a1b2c3d", CHERRY_PICK_ERROR, "git stash && git cherry-pick a1b2c3d"),
            ("git rebase -i HEAD~7", REBASE_ERROR, "git stash && git rebase -i HEAD~7"),
        ] {
            assert_eq!(get_new_command(&cmd(script, output)), new_command, "{script}");
        }
    }
}
