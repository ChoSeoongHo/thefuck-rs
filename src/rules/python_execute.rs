//! Port of `thefuck/rules/python_execute.py`.
//!
//! Appends .py when executing python files.

use crate::prelude::*;

fn match_(command: &Command) -> bool {
    for_app(command, &["python"], |command| !command.script.ends_with(".py"))
}

fn get_new_command(command: &Command) -> NewCommand {
    format!("{}.py", command.script).into()
}

pub const RULE: RuleDef = RuleDef::new("python_execute", match_, get_new_command);

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::*;

    #[test]
    fn test_match() {
        for script in ["python foo", "python bar"] {
            assert!(match_(&cmd(script, "")), "{script}");
        }
    }

    #[test]
    fn test_get_new_command() {
        for (script, new_command) in [("python foo", "python foo.py"), ("python bar", "python bar.py")] {
            assert_eq!(get_new_command(&cmd(script, "")), new_command, "{script}");
        }
    }
}
