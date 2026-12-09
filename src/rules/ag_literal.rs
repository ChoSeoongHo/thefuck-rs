//! Port of `thefuck/rules/ag_literal.py`.

use crate::prelude::*;

fn match_(command: &Command) -> bool {
    for_app(command, &["ag"], |command| command.output().ends_with("run ag with -Q\n"))
}

fn get_new_command(command: &Command) -> NewCommand {
    command.script.replacen("ag", "ag -Q", 1).into()
}

pub const RULE: RuleDef = RuleDef::new("ag_literal", match_, get_new_command);

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::*;

    const OUTPUT: &str = "ERR: Bad regex! pcre_compile() failed at position 1: missing )\nIf you meant to search for a literal string, run ag with -Q\n";

    #[test]
    fn test_match() {
        assert!(match_(&cmd("ag \\(", OUTPUT)));
    }

    #[test]
    fn test_not_match() {
        assert!(!match_(&cmd("ag foo", "")));
    }

    #[test]
    fn test_get_new_command() {
        assert_eq!(get_new_command(&cmd("ag \\(", OUTPUT)), "ag -Q \\(");
    }
}
