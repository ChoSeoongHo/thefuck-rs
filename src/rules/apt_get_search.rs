//! Port of `thefuck/rules/apt_get_search.py`.

use crate::prelude::*;
use crate::specific::apt_available;

fn match_(command: &Command) -> bool {
    for_app(command, &["apt-get"], |command| command.script.starts_with("apt-get search"))
}

fn get_new_command(command: &Command) -> NewCommand {
    pyre::sub(r"^apt-get", "apt-cache", &command.script).into()
}

pub const RULE: RuleDef =
    RuleDef { enabled_by_default: apt_available, ..RuleDef::new("apt_get_search", match_, get_new_command) };

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::*;

    #[test]
    fn test_match() {
        assert!(match_(&cmd("apt-get search foo", "")));
    }

    #[test]
    fn test_not_match() {
        for script in [
            "apt-cache search foo",
            "aptitude search foo",
            "apt search foo",
            "apt-get install foo",
            "apt-get source foo",
            "apt-get clean",
            "apt-get remove",
            "apt-get update",
        ] {
            assert!(!match_(&cmd(script, "")), "{script}");
        }
    }

    #[test]
    fn test_get_new_command() {
        assert_eq!(get_new_command(&cmd("apt-get search foo", "")), "apt-cache search foo");
    }

    #[test]
    fn enabled_only_with_apt_get() {
        mock_which(|name| (name == "apt-get").then(|| "/usr/bin/apt-get".to_string()));
        assert!((RULE.enabled_by_default)());
        mock_which(|_| None);
        assert!(!(RULE.enabled_by_default)());
    }
}
