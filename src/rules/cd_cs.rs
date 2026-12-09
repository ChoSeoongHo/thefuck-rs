//! Port of `thefuck/rules/cd_cs.py`.
//!
//! Redirects cs to cd when there is a typo. Due to the proximity of the keys
//! d and s this seems like a common typo.

use crate::prelude::*;

fn match_(command: &Command) -> bool {
    pystr::at(command.script_parts(), 0) == "cs"
}

fn get_new_command(command: &Command) -> NewCommand {
    format!("cd{}", pystr::slice(&command.script, Some(2), None)).into()
}

pub const RULE: RuleDef = RuleDef { priority: 900, ..RuleDef::new("cd_cs", match_, get_new_command) };

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::*;

    #[test]
    fn test_match() {
        assert!(match_(&cmd("cs", "cs: command not found")));
        assert!(match_(&cmd("cs /etc/", "cs: command not found")));
    }

    #[test]
    fn test_not_match() {
        assert!(!match_(&cmd("cd /etc/", "")));
    }

    #[test]
    fn test_get_new_command() {
        assert_eq!(get_new_command(&cmd("cs /etc/", "cs: command not found")), "cd /etc/");
    }

    #[test]
    fn priority_is_900() {
        assert_eq!(RULE.priority, 900);
    }
}
