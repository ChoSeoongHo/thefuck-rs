//! Port of `thefuck/rules/test.py.py`.

use crate::prelude::*;

fn match_(command: &Command) -> bool {
    command.script == "test.py" && command.output().contains("not found")
}

fn get_new_command(_command: &Command) -> NewCommand {
    "pytest".into()
}

// Make it come before the python_command rule.
pub const RULE: RuleDef = RuleDef { priority: 900, ..RuleDef::new("test.py", match_, get_new_command) };

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::*;

    #[test]
    fn test_match() {
        assert!(match_(&cmd("test.py", "bash: test.py: command not found")));
        assert!(!match_(&cmd("test.py", "")));
        assert!(!match_(&cmd("test.py arg", "not found")));
        assert!(!match_(&cmd("other.py", "not found")));
    }

    #[test]
    fn test_get_new_command() {
        assert_eq!(get_new_command(&cmd("test.py", "not found")), "pytest");
    }

    #[test]
    fn test_priority() {
        assert_eq!(RULE.priority, 900);
        assert_eq!(RULE.name, "test.py");
    }
}
