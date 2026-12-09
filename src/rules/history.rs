//! Port of `thefuck/rules/history.py`.

use crate::prelude::*;
use crate::utils::get_valid_history_without_current;

fn match_(command: &Command) -> bool {
    !get_close_matches(&command.script, &get_valid_history_without_current(command)).is_empty()
}

fn get_new_command(command: &Command) -> NewCommand {
    get_closest(&command.script, &get_valid_history_without_current(command)).into()
}

pub const RULE: RuleDef = RuleDef { priority: 9999, ..RuleDef::new("history", match_, get_new_command) };

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::*;

    fn setup() {
        mock_valid_history(&["ls cat", "diff x"]);
    }

    #[test]
    fn test_match() {
        setup();
        for script in ["ls cet", "daff x"] {
            assert!(match_(&cmd(script, "")), "{script}");
        }
    }

    #[test]
    fn test_not_match() {
        setup();
        for script in ["apt-get", "nocommand y"] {
            assert!(!match_(&cmd(script, "")), "{script}");
        }
    }

    #[test]
    fn test_get_new_command() {
        setup();
        for (script, result) in [("ls cet", "ls cat"), ("daff x", "diff x")] {
            assert_eq!(get_new_command(&cmd(script, "")), result, "{script}");
        }
    }

    #[test]
    fn priority_is_9999() {
        assert_eq!(RULE.priority, 9999);
    }
}
