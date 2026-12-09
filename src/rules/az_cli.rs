//! Port of `thefuck/rules/az_cli.py`.

use crate::prelude::*;

const INVALID_CHOICE: &str = "(?=az)(?:.*): '(.*)' is not in the '.*' command group.";
const OPTIONS: &str = "^The most similar choice to '.*' is:\n\\s*(.*)$";

fn match_(command: &Command) -> bool {
    for_app(command, &["az"], |command| {
        command.output().contains("is not in the") && command.output().contains("command group")
    })
}

fn get_new_command(command: &Command) -> NewCommand {
    let mistake = pyre::search(INVALID_CHOICE, command.output())
        .unwrap_or_else(|| panic!("AttributeError: 'NoneType' object has no attribute 'group'"))
        .at(1)
        .to_string();
    let options = pyre::findall_flags(OPTIONS, command.output(), pyre::MULTILINE);
    options.iter().map(|o| replace_argument(&command.script, &mistake, o)).collect::<Vec<_>>().into()
}

pub const RULE: RuleDef = RuleDef::new("az_cli", match_, get_new_command);

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::*;

    const NO_SUGGESTIONS: &str = "az provider: error: the following arguments are required: _subcommand
usage: az provider [-h] {list,show,register,unregister,operation} ...
";

    const MISSPELLED_COMMAND: &str = "az: 'providers' is not in the 'az' command group. See 'az --help'.

The most similar choice to 'providers' is:
    provider
";

    const MISSPELLED_SUBCOMMAND: &str =
        "az provider: 'lis' is not in the 'az provider' command group. See 'az provider --help'.

The most similar choice to 'lis' is:
    list
";

    #[test]
    fn test_match() {
        for command in [cmd("az providers", MISSPELLED_COMMAND), cmd("az provider lis", MISSPELLED_SUBCOMMAND)] {
            assert!(match_(&command), "{}", command.script);
        }
    }

    #[test]
    fn test_not_match() {
        assert!(!match_(&cmd("az provider", NO_SUGGESTIONS)));
    }

    #[test]
    fn test_get_new_command() {
        assert_eq!(get_new_command(&cmd("az providers list", MISSPELLED_COMMAND)), vec!["az provider list"]);
        assert_eq!(get_new_command(&cmd("az provider lis", MISSPELLED_SUBCOMMAND)), vec!["az provider list"]);
    }
}
