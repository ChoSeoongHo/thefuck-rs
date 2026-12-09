//! Port of `thefuck/rules/conda_mistype.py`.

use crate::prelude::*;

/// Match a mistyped command.
fn match_(command: &Command) -> bool {
    for_app(command, &["conda"], |command| command.output().contains("Did you mean 'conda"))
}

fn get_new_command(command: &Command) -> NewCommand {
    let found = pyre::findall("'conda ([^']*)'", command.output());
    let broken_cmd = pystr::at(&found, 0);
    let correct_cmd = pystr::at(&found, 1);
    replace_command(command, broken_cmd, &[correct_cmd.as_str()]).into()
}

pub const RULE: RuleDef = RuleDef::new("conda_mistype", match_, get_new_command);

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::*;

    const MISTYPE_RESPONSE: &str =
        "\n\nCommandNotFoundError: No command 'conda lst'.\nDid you mean 'conda list'?\n\n    ";

    #[test]
    fn test_match() {
        assert!(match_(&cmd("conda lst", MISTYPE_RESPONSE)));
        let err_response = "bash: codna: command not found";
        assert!(!match_(&cmd("codna list", err_response)));
    }

    #[test]
    fn test_get_new_command() {
        assert_eq!(get_new_command(&cmd("conda lst", MISTYPE_RESPONSE)), vec!["conda list"]);
    }
}
