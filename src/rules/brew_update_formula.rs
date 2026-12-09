//! Port of `thefuck/rules/brew_update_formula.py`.

use crate::prelude::*;

fn match_(command: &Command) -> bool {
    for_app_at_least(command, &["brew"], 2, |command| {
        command.script.contains("update")
            && command.output().contains("Error: This command updates brew itself")
            && command.output().contains("Use `brew upgrade")
    })
}

fn get_new_command(command: &Command) -> NewCommand {
    command.script.replace("update", "upgrade").into()
}

pub const RULE: RuleDef = RuleDef::new("brew_update_formula", match_, get_new_command);

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::*;

    const OUTPUT: &str =
        "Error: This command updates brew itself, and does not take formula names.\nUse `brew upgrade thefuck`.";

    #[test]
    fn test_match() {
        assert!(match_(&cmd("brew update thefuck", OUTPUT)));
    }

    #[test]
    fn test_not_match() {
        for script in ["brew upgrade foo", "brew update"] {
            assert!(!match_(&cmd(script, "")), "{script}");
        }
    }

    #[test]
    fn test_get_new_command() {
        for (script, formula) in [("brew update foo", "foo"), ("brew update bar zap", "bar zap")] {
            assert_eq!(get_new_command(&cmd(script, OUTPUT)), format!("brew upgrade {formula}"), "{script}");
        }
    }
}
