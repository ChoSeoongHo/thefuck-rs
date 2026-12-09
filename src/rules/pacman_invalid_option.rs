//! Port of `thefuck/rules/pacman_invalid_option.py`.

use crate::prelude::*;

fn match_(command: &Command) -> bool {
    sudo_support(command, |command| {
        for_app(command, &["pacman"], |command| {
            command.output().starts_with("error: invalid option '-")
                && "surqfdvt".chars().any(|option| command.script.contains(&format!(" -{option}")))
        })
    })
}

fn get_new_command(command: &Command) -> NewCommand {
    let found = pyre::findall(r" -[dfqrstuv]", &command.script);
    let option = pystr::at(&found, 0);
    pyre::sub(option, &option.to_uppercase(), &command.script).into()
}

// The original assigns the whole `archlinux_env()` tuple to `enabled_by_default`,
// which is always truthy, so the rule is always enabled.
pub const RULE: RuleDef = RuleDef::new("pacman_invalid_option", match_, get_new_command);

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::*;

    const GOOD_OUTPUT: &str = "community/shared_meataxe 1.0-3\n    A set of programs for working with matrix representations over finite fields\n";
    const BAD_OUTPUT: &str = "error: invalid option '-";

    #[test]
    fn test_not_match_good_output() {
        for option in "SURQFDVT".chars() {
            assert!(!match_(&cmd(&format!("pacman -{option}s meat"), GOOD_OUTPUT)), "{option}");
        }
    }

    #[test]
    fn test_not_match_bad_output() {
        for option in "azxcbnm".chars() {
            assert!(!match_(&cmd(&format!("pacman -{option}v meat"), BAD_OUTPUT)), "{option}");
        }
    }

    #[test]
    fn test_match() {
        for option in "surqfdvt".chars() {
            assert!(match_(&cmd(&format!("pacman -{option}v meat"), BAD_OUTPUT)), "{option}");
        }
    }

    #[test]
    fn test_get_new_command() {
        for option in "surqfdvt".chars() {
            let new_command = get_new_command(&cmd(&format!("pacman -{option}v meat"), ""));
            assert_eq!(new_command, format!("pacman -{}v meat", option.to_uppercase()), "{option}");
        }
    }

    #[test]
    fn always_enabled() {
        assert!((RULE.enabled_by_default)());
    }
}
