//! Port of `thefuck/rules/long_form_help.py`.

use crate::prelude::*;

/// Regex matching a suggested help command from the tool output.
const HELP_REGEX: &str = r"(?:Run|Try) '([^']+)'(?: or '[^']+')? for (?:details|more information).";

fn match_(command: &Command) -> bool {
    pyre::search_flags(HELP_REGEX, command.output(), pyre::IGNORECASE).is_some() || command.output().contains("--help")
}

fn get_new_command(command: &Command) -> NewCommand {
    if pyre::search(HELP_REGEX, command.output()).is_some() {
        let match_obj = pyre::search_flags(HELP_REGEX, command.output(), pyre::IGNORECASE)
            .unwrap_or_else(|| panic!("AttributeError: 'NoneType' object has no attribute 'group'"));
        return match_obj.at(1).to_string().into();
    }
    replace_argument(&command.script, "-h", "--help").into()
}

pub const RULE: RuleDef = RuleDef { priority: 5000, ..RuleDef::new("long_form_help", match_, get_new_command) };

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::*;

    #[test]
    fn test_match() {
        assert!(match_(&cmd("grep -h", "Try 'grep --help' for more information.")));
    }

    #[test]
    fn test_not_match() {
        assert!(!match_(&cmd("", "")));
    }

    #[test]
    fn test_get_new_command() {
        for (before, after) in [
            ("grep -h", "grep --help"),
            ("tar -h", "tar --help"),
            ("docker run -h", "docker run --help"),
            ("cut -h", "cut --help"),
        ] {
            assert_eq!(get_new_command(&cmd(before, "")), after, "{before}");
        }
    }

    #[test]
    fn test_priority_and_enabled() {
        assert_eq!(RULE.priority, 5000);
        assert!((RULE.enabled_by_default)());
    }
}
