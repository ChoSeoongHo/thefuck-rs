//! Port of `thefuck/rules/remove_trailing_cedilla.py`.

use crate::prelude::*;

const CEDILLA: &str = "ç";

fn match_(command: &Command) -> bool {
    command.script.ends_with(CEDILLA)
}

fn get_new_command(command: &Command) -> NewCommand {
    pystr::slice(&command.script, None, Some(-1)).into()
}

pub const RULE: RuleDef = RuleDef::new("remove_trailing_cedilla", match_, get_new_command);

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::*;

    #[test]
    fn test_match() {
        for script in [format!("wrong{CEDILLA}"), format!("wrong with args{CEDILLA}")] {
            assert!(match_(&cmd(&script, "")), "{script}");
        }
    }

    #[test]
    fn test_get_new_command() {
        for (script, new_command) in
            [(format!("wrong{CEDILLA}"), "wrong"), (format!("wrong with args{CEDILLA}"), "wrong with args")]
        {
            assert_eq!(get_new_command(&cmd(&script, "")), new_command, "{script}");
        }
    }
}
