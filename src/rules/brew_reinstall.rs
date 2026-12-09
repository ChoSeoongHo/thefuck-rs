//! Port of `thefuck/rules/brew_reinstall.py`.

use crate::prelude::*;

const WARNING_REGEX: &str = "Warning: (?:.(?!is ))+ is already installed and up-to-date";
const MESSAGE_REGEX: &str = "To reinstall (?:(?!, ).)+, run `brew reinstall [^`]+`";

fn match_(command: &Command) -> bool {
    for_app_at_least(command, &["brew"], 2, |command| {
        command.script.contains("install")
            && pyre::search(WARNING_REGEX, command.output()).is_some()
            && pyre::search(MESSAGE_REGEX, command.output()).is_some()
    })
}

fn get_new_command(command: &Command) -> NewCommand {
    command.script.replace("install", "reinstall").into()
}

pub const RULE: RuleDef = RuleDef::new("brew_reinstall", match_, get_new_command);

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::*;

    const OUTPUT: &str =
        "Warning: thefuck 9.9 is already installed and up-to-date\nTo reinstall 9.9, run `brew reinstall thefuck`";

    #[test]
    fn test_match() {
        assert!(match_(&cmd("brew install thefuck", OUTPUT)));
    }

    #[test]
    fn test_not_match() {
        for script in ["brew reinstall thefuck", "brew install foo"] {
            assert!(!match_(&cmd(script, "")), "{script}");
        }
    }

    #[test]
    fn test_get_new_command() {
        for (script, formula) in [("brew install foo", "foo"), ("brew install bar zap", "bar zap")] {
            assert_eq!(get_new_command(&cmd(script, OUTPUT)), format!("brew reinstall {formula}"), "{script}");
        }
    }
}
