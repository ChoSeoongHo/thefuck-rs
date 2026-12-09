//! Port of `thefuck/rules/quotation_marks.py`.

use crate::prelude::*;

fn match_(command: &Command) -> bool {
    command.script.contains('\'') && command.script.contains('"')
}

fn get_new_command(command: &Command) -> NewCommand {
    command.script.replace('\'', "\"").into()
}

pub const RULE: RuleDef = RuleDef::new("quotation_marks", match_, get_new_command);

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::*;

    #[test]
    fn test_match() {
        for script in ["git commit -m 'My Message\"", "git commit -am \"Mismatched Quotation Marks'", "echo \"hello'"] {
            assert!(match_(&cmd(script, "")), "{script}");
        }
    }

    #[test]
    fn test_get_new_command() {
        for (script, new_command) in [
            ("git commit -m 'My Message\"", "git commit -m \"My Message\""),
            ("git commit -am \"Mismatched Quotation Marks'", "git commit -am \"Mismatched Quotation Marks\""),
            ("echo \"hello'", "echo \"hello\""),
        ] {
            assert_eq!(get_new_command(&cmd(script, "")), new_command, "{script}");
        }
    }
}
