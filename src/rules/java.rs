//! Port of `thefuck/rules/java.py`.

use crate::prelude::*;

fn match_(command: &Command) -> bool {
    for_app(command, &["java"], |command| command.script.ends_with(".java"))
}

fn get_new_command(command: &Command) -> NewCommand {
    pystr::slice(&command.script, None, Some(-5)).into()
}

pub const RULE: RuleDef = RuleDef::new("java", match_, get_new_command);

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::*;

    #[test]
    fn test_match() {
        for script in ["java foo.java", "java bar.java"] {
            assert!(match_(&cmd(script, "")), "{script}");
        }
    }

    #[test]
    fn test_get_new_command() {
        for (script, new_command) in [("java foo.java", "java foo"), ("java bar.java", "java bar")] {
            assert_eq!(get_new_command(&cmd(script, "")), new_command, "{script}");
        }
    }
}
