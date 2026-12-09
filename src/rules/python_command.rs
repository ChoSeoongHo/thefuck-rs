//! Port of `thefuck/rules/python_command.py`.
//!
//! Adds a `python` prefix to the command if the script does not have execute
//! permission or is interpreted as a shell script.

use crate::prelude::*;

fn match_(command: &Command) -> bool {
    sudo_support(command, |command| {
        let parts = command.script_parts();
        !parts.is_empty()
            && parts[0].ends_with(".py")
            && (command.output().contains("Permission denied") || command.output().contains("command not found"))
    })
}

fn get_new_command(command: &Command) -> NewCommand {
    sudo_support(command, |command| format!("python {}", command.script).into())
}

pub const RULE: RuleDef = RuleDef::new("python_command", match_, get_new_command);

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::*;

    #[test]
    fn test_match() {
        assert!(match_(&cmd("temp.py", "Permission denied")));
        assert!(!match_(&cmd("", "")));
    }

    #[test]
    fn test_get_new_command() {
        assert_eq!(get_new_command(&cmd("./test_sudo.py", "")), "python ./test_sudo.py");
    }
}
