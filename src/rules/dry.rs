//! Port of `thefuck/rules/dry.py`.

use crate::prelude::*;

fn match_(command: &Command) -> bool {
    let split_command = command.script_parts();
    split_command.len() >= 2 && split_command[0] == split_command[1]
}

fn get_new_command(command: &Command) -> NewCommand {
    pystr::tail(command.script_parts(), 1).join(" ").into()
}

// it should be rare enough to actually have to type twice the same word, so
// this rule can have a higher priority to come before things like "cd cd foo"
pub const RULE: RuleDef = RuleDef { priority: 900, ..RuleDef::new("dry", match_, get_new_command) };

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::*;

    #[test]
    fn test_match() {
        for script in ["cd cd foo", "git git push origin/master"] {
            assert!(match_(&cmd(script, "")), "{script}");
        }
    }

    #[test]
    fn test_get_new_command() {
        for (script, new_command) in [("cd cd foo", "cd foo"), ("git git push origin/master", "git push origin/master")]
        {
            assert_eq!(get_new_command(&cmd(script, "")), new_command, "{script}");
        }
    }

    #[test]
    fn priority_is_900() {
        assert_eq!(RULE.priority, 900);
    }
}
