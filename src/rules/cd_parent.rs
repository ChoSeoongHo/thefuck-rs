//! Port of `thefuck/rules/cd_parent.py`.
//!
//! Adds the missing space between the cd command and the target directory
//! when trying to cd to the parent directory (`cd..`).

use crate::prelude::*;

fn match_(command: &Command) -> bool {
    command.script == "cd.."
}

fn get_new_command(_command: &Command) -> NewCommand {
    "cd ..".into()
}

pub const RULE: RuleDef = RuleDef::new("cd_parent", match_, get_new_command);

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::*;

    #[test]
    fn test_match() {
        assert!(match_(&cmd("cd..", "cd..: command not found")));
        assert!(!match_(&cmd("", "")));
    }

    #[test]
    fn test_get_new_command() {
        assert_eq!(get_new_command(&cmd("cd..", "")), "cd ..");
    }
}
