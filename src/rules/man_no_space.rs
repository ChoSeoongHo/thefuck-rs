//! Port of `thefuck/rules/man_no_space.py`.

use crate::prelude::*;

fn match_(command: &Command) -> bool {
    command.script.starts_with("man") && command.output().to_lowercase().contains("command not found")
}

fn get_new_command(command: &Command) -> NewCommand {
    format!("man {}", pystr::slice(&command.script, Some(3), None)).into()
}

pub const RULE: RuleDef = RuleDef { priority: 2000, ..RuleDef::new("man_no_space", match_, get_new_command) };

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::*;

    #[test]
    fn test_match() {
        assert!(match_(&cmd("mandiff", "mandiff: command not found")));
        assert!(!match_(&cmd("", "")));
    }

    #[test]
    fn test_get_new_command() {
        assert_eq!(get_new_command(&cmd("mandiff", "")), "man diff");
    }
}
