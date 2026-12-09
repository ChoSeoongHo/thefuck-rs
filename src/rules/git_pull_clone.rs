//! Port of `thefuck/rules/git_pull_clone.py`.

use crate::prelude::*;

fn match_(command: &Command) -> bool {
    git_support(command, |command| {
        command.output().contains("fatal: Not a git repository")
            && command.output().contains("Stopping at filesystem boundary (GIT_DISCOVERY_ACROSS_FILESYSTEM not set).")
    })
}

fn get_new_command(command: &Command) -> NewCommand {
    git_support(command, |command| replace_argument(&command.script, "pull", "clone").into())
}

pub const RULE: RuleDef = RuleDef::new("git_pull_clone", match_, get_new_command);

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::*;

    const GIT_ERR: &str = "
fatal: Not a git repository (or any parent up to mount point /home)
Stopping at filesystem boundary (GIT_DISCOVERY_ACROSS_FILESYSTEM not set).
";

    #[test]
    fn test_match() {
        assert!(match_(&cmd("git pull git@github.com:mcarton/thefuck.git", GIT_ERR)));
    }

    #[test]
    fn test_get_new_command() {
        assert_eq!(
            get_new_command(&cmd("git pull git@github.com:mcarton/thefuck.git", GIT_ERR)),
            "git clone git@github.com:mcarton/thefuck.git"
        );
    }
}
