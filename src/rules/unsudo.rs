//! Port of `thefuck/rules/unsudo.py`.

use crate::prelude::*;

const PATTERNS: [&str; 1] = ["you cannot perform this operation as root"];

fn match_(command: &Command) -> bool {
    let parts = command.script_parts();
    if !parts.is_empty() && parts[0] != "sudo" {
        return false;
    }

    let output = command.output().to_lowercase();
    PATTERNS.iter().any(|pattern| output.contains(pattern))
}

fn get_new_command(command: &Command) -> NewCommand {
    pystr::tail(command.script_parts(), 1).join(" ").into()
}

pub const RULE: RuleDef = RuleDef::new("unsudo", match_, get_new_command);

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::*;

    #[test]
    fn test_match() {
        assert!(match_(&cmd("sudo ls", "you cannot perform this operation as root")));
    }

    #[test]
    fn test_not_match() {
        assert!(!match_(&cmd("", "")));
        assert!(!match_(&cmd("sudo ls", "Permission denied")));
        assert!(!match_(&cmd("ls", "you cannot perform this operation as root")));
    }

    #[test]
    fn test_get_new_command() {
        for (before, after) in [("sudo ls", "ls"), ("sudo pacaur -S helloworld", "pacaur -S helloworld")] {
            assert_eq!(get_new_command(&cmd(before, "")), after, "{before}");
        }
    }
}
