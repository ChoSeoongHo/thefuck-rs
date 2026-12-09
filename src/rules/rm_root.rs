//! Port of `thefuck/rules/rm_root.py`.

use crate::prelude::*;

fn match_(command: &Command) -> bool {
    sudo_support(command, |command| {
        let parts = command.script_parts();
        !parts.is_empty()
            && parts.iter().any(|p| p == "rm")
            && parts.iter().any(|p| p == "/")
            && !command.script.contains("--no-preserve-root")
            && command.output().contains("--no-preserve-root")
    })
}

fn get_new_command(command: &Command) -> NewCommand {
    sudo_support(command, |command| format!("{} --no-preserve-root", command.script).into())
}

pub const RULE: RuleDef = RuleDef { enabled_by_default: || false, ..RuleDef::new("rm_root", match_, get_new_command) };

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::*;

    #[test]
    fn test_match() {
        assert!(match_(&cmd("rm -rf /", "add --no-preserve-root")));
    }

    #[test]
    fn test_not_match() {
        for (script, output) in
            [("ls", "add --no-preserve-root"), ("rm --no-preserve-root /", "add --no-preserve-root"), ("rm -rf /", "")]
        {
            assert!(!match_(&cmd(script, output)), "{script}");
        }
    }

    #[test]
    fn test_get_new_command() {
        assert_eq!(get_new_command(&cmd("rm -rf /", "")), "rm -rf / --no-preserve-root");
    }

    #[test]
    fn disabled_by_default() {
        assert!(!(RULE.enabled_by_default)());
    }
}
