//! Port of `thefuck/rules/sl_ls.py`.

use crate::prelude::*;

fn match_(command: &Command) -> bool {
    command.script == "sl"
}

fn get_new_command(_command: &Command) -> NewCommand {
    "ls".into()
}

pub const RULE: RuleDef = RuleDef::new("sl_ls", match_, get_new_command);

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::*;

    #[test]
    fn test_match() {
        assert!(match_(&cmd("sl", "")));
        assert!(!match_(&cmd("ls", "")));
    }

    #[test]
    fn test_get_new_command() {
        assert_eq!(get_new_command(&cmd("sl", "")), "ls");
    }
}
