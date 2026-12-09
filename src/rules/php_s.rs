//! Port of `thefuck/rules/php_s.py`.

use crate::prelude::*;

fn match_(command: &Command) -> bool {
    for_app_at_least(command, &["php"], 2, |command| {
        let parts = command.script_parts();
        parts.iter().any(|p| p == "-s") && pystr::at(parts, -1) != "-s"
    })
}

fn get_new_command(command: &Command) -> NewCommand {
    replace_argument(&command.script, "-s", "-S").into()
}

pub const RULE: RuleDef = RuleDef::new("php_s", match_, get_new_command);

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::*;

    #[test]
    fn test_match() {
        for script in ["php -s localhost:8000", "php -t pub -s 0.0.0.0:8080"] {
            assert!(match_(&cmd(script, "")), "{script}");
        }
    }

    #[test]
    fn test_not_match() {
        for script in ["php -S localhost:8000", "vim php -s"] {
            assert!(!match_(&cmd(script, "")), "{script}");
        }
    }

    #[test]
    fn test_get_new_command() {
        for (script, new_command) in [
            ("php -s localhost:8000", "php -S localhost:8000"),
            ("php -t pub -s 0.0.0.0:8080", "php -t pub -S 0.0.0.0:8080"),
        ] {
            assert_eq!(get_new_command(&cmd(script, "")), new_command, "{script}");
        }
    }
}
