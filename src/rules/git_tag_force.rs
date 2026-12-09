//! Port of `thefuck/rules/git_tag_force.py`.

use crate::prelude::*;

fn match_(command: &Command) -> bool {
    git_support(command, |command| {
        command.script_parts().iter().any(|p| p == "tag") && command.output().contains("already exists")
    })
}

fn get_new_command(command: &Command) -> NewCommand {
    git_support(command, |command| replace_argument(&command.script, "tag", "tag --force").into())
}

pub const RULE: RuleDef = RuleDef::new("git_tag_force", match_, get_new_command);

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::*;

    const OUTPUT: &str = "fatal: tag 'alert' already exists";

    #[test]
    fn test_match() {
        assert!(match_(&cmd("git tag alert", OUTPUT)));
        assert!(!match_(&cmd("git tag alert", "")));
    }

    #[test]
    fn test_get_new_command() {
        assert_eq!(get_new_command(&cmd("git tag alert", OUTPUT)), "git tag --force alert");
    }
}
