//! Port of `thefuck/rules/yarn_alias.py`.

use crate::prelude::*;

fn match_(command: &Command) -> bool {
    for_app_at_least(command, &["yarn"], 1, |command| command.output().contains("Did you mean"))
}

fn get_new_command(command: &Command) -> NewCommand {
    let broken = pystr::at(command.script_parts(), 1);
    let found = pyre::findall(r#"Did you mean [`"](?:yarn )?([^`"]*)[`"]"#, command.output());
    let fix = pystr::at(&found, 0);

    replace_argument(&command.script, broken, fix).into()
}

pub const RULE: RuleDef = RuleDef::new("yarn_alias", match_, get_new_command);

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::*;

    const OUTPUT_REMOVE: &str = "error Did you mean `yarn remove`?";
    const OUTPUT_ETL: &str = "error Command \"etil\" not found. Did you mean \"etl\"?";
    const OUTPUT_LIST: &str = "error Did you mean `yarn list`?";

    #[test]
    fn test_match() {
        for (script, output) in [("yarn rm", OUTPUT_REMOVE), ("yarn etil", OUTPUT_ETL), ("yarn ls", OUTPUT_LIST)] {
            assert!(match_(&cmd(script, output)), "{script}");
        }
    }

    #[test]
    fn test_get_new_command() {
        for (script, output, new_command) in [
            ("yarn rm", OUTPUT_REMOVE, "yarn remove"),
            ("yarn etil", OUTPUT_ETL, "yarn etl"),
            ("yarn ls", OUTPUT_LIST, "yarn list"),
        ] {
            assert_eq!(get_new_command(&cmd(script, output)), new_command, "{script}");
        }
    }
}
