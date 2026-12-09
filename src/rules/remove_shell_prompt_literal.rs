//! Port of `thefuck/rules/remove_shell_prompt_literal.py`.

use crate::prelude::*;

fn match_(command: &Command) -> bool {
    command.output().contains("$: command not found") && pyre::search(r"^[\s]*\$ [\S]+", &command.script).is_some()
}

fn get_new_command(command: &Command) -> NewCommand {
    pystr::lstrip_chars(&command.script, "$ ").into()
}

pub const RULE: RuleDef = RuleDef::new("remove_shell_prompt_literal", match_, get_new_command);

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::*;

    const OUTPUT: &str = "$: command not found";

    #[test]
    fn test_match() {
        for script in ["$ cd newdir", " $ cd newdir", "$ $ cd newdir", " $ $ cd newdir"] {
            assert!(match_(&cmd(script, OUTPUT)), "{script}");
        }
    }

    #[test]
    fn test_not_match() {
        for (script, output) in [
            ("$", "$: command not found"),
            (" $", "$: command not found"),
            ("$?", "127: command not found"),
            (" $?", "127: command not found"),
            ("", ""),
        ] {
            assert!(!match_(&cmd(script, output)), "{script}");
        }
    }

    #[test]
    fn test_get_new_command() {
        for (script, new_command) in [
            ("$ cd newdir", "cd newdir"),
            ("$ $ cd newdir", "cd newdir"),
            ("$ python3 -m virtualenv env", "python3 -m virtualenv env"),
            (" $ $ $ python3 -m virtualenv env", "python3 -m virtualenv env"),
        ] {
            assert_eq!(get_new_command(&cmd(script, OUTPUT)), new_command, "{script}");
        }
    }
}
