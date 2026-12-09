//! Port of `thefuck/rules/cargo.py`.

use crate::prelude::*;

fn match_(command: &Command) -> bool {
    command.script == "cargo"
}

fn get_new_command(_command: &Command) -> NewCommand {
    "cargo build".into()
}

pub const RULE: RuleDef = RuleDef::new("cargo", match_, get_new_command);

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::*;

    #[test]
    fn test_match() {
        assert!(match_(&cmd("cargo", "")));
    }

    #[test]
    fn test_not_match() {
        for script in ["cargo build", "cargo ", " cargo", "cargo2", "", "ls"] {
            assert!(!match_(&cmd(script, "")), "{script:?}");
        }
    }

    #[test]
    fn test_get_new_command() {
        assert_eq!(get_new_command(&cmd("cargo", "")), "cargo build");
    }
}
