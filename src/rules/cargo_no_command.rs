//! Port of `thefuck/rules/cargo_no_command.py`.

use crate::prelude::*;

fn match_(command: &Command) -> bool {
    for_app_at_least(command, &["cargo"], 1, |command| {
        command.output().to_lowercase().contains("no such subcommand") && command.output().contains("Did you mean")
    })
}

fn get_new_command(command: &Command) -> NewCommand {
    let broken = pystr::at(command.script_parts(), 1);
    let fix = pystr::at(&pyre::findall("Did you mean `([^`]*)`", command.output()), 0).clone();

    replace_argument(&command.script, broken, &fix).into()
}

pub const RULE: RuleDef = RuleDef::new("cargo_no_command", match_, get_new_command);

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::*;

    const NO_SUCH_SUBCOMMAND_OLD: &str = "No such subcommand\n\n        Did you mean `build`?\n";
    const NO_SUCH_SUBCOMMAND: &str = "error: no such subcommand\n\n\tDid you mean `build`?\n";

    #[test]
    fn test_match() {
        for command in [cmd("cargo buid", NO_SUCH_SUBCOMMAND_OLD), cmd("cargo buils", NO_SUCH_SUBCOMMAND)] {
            assert!(match_(&command), "{}", command.script);
        }
    }

    #[test]
    fn test_get_new_command() {
        for (command, new_command) in [
            (cmd("cargo buid", NO_SUCH_SUBCOMMAND_OLD), "cargo build"),
            (cmd("cargo buils", NO_SUCH_SUBCOMMAND), "cargo build"),
        ] {
            assert_eq!(get_new_command(&command), new_command, "{}", command.script);
        }
    }
}
