//! Port of `thefuck/rules/aws_cli.py`.

use crate::prelude::*;

const INVALID_CHOICE: &str = "(?<=Invalid choice: ')(.*)(?=', maybe you meant:)";
const OPTIONS: &str = "^\\s*\\*\\s(.*)";

fn match_(command: &Command) -> bool {
    for_app(command, &["aws"], |command| {
        command.output().contains("usage:") && command.output().contains("maybe you meant:")
    })
}

fn get_new_command(command: &Command) -> NewCommand {
    let mistake = pyre::search(INVALID_CHOICE, command.output())
        .unwrap_or_else(|| panic!("AttributeError: 'NoneType' object has no attribute 'group'"))
        .as_str()
        .to_string();
    let options = pyre::findall_flags(OPTIONS, command.output(), pyre::MULTILINE);
    options.iter().map(|o| replace_argument(&command.script, &mistake, o)).collect::<Vec<_>>().into()
}

pub const RULE: RuleDef = RuleDef::new("aws_cli", match_, get_new_command);

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::*;

    const NO_SUGGESTIONS: &str = "usage: aws [options] <command> <subcommand> [<subcommand> ...] [parameters]
To see help text, you can run:

  aws help
  aws <command> help
  aws <command> <subcommand> help
aws: error: argument command: Invalid choice, valid choices are:

dynamodb                                 | dynamodbstreams
ec2                                      | ecr
";

    const MISSPELLED_COMMAND: &str = "usage: aws [options] <command> <subcommand> [<subcommand> ...] [parameters]
To see help text, you can run:

  aws help
  aws <command> help
  aws <command> <subcommand> help
aws: error: argument command: Invalid choice, valid choices are:

dynamodb                                 | dynamodbstreams
ec2                                      | ecr


Invalid choice: 'dynamdb', maybe you meant:

  * dynamodb
";

    const MISSPELLED_SUBCOMMAND: &str = "usage: aws [options] <command> <subcommand> [<subcommand> ...] [parameters]
To see help text, you can run:

  aws help
  aws <command> help
  aws <command> <subcommand> help
aws: error: argument operation: Invalid choice, valid choices are:

query                                    | scan
update-item                              | update-table


Invalid choice: 'scn', maybe you meant:

  * scan
";

    const MISSPELLED_SUBCOMMAND_WITH_MULTIPLE_OPTIONS: &str =
        "usage: aws [options] <command> <subcommand> [<subcommand> ...] [parameters]
To see help text, you can run:

  aws help
  aws <command> help
  aws <command> <subcommand> help
aws: error: argument operation: Invalid choice, valid choices are:

describe-table                           | get-item
list-tables                              | put-item


Invalid choice: 't-item', maybe you meant:

  * put-item
  * get-item
";

    #[test]
    fn test_match() {
        for command in [
            cmd("aws dynamdb scan", MISSPELLED_COMMAND),
            cmd("aws dynamodb scn", MISSPELLED_SUBCOMMAND),
            cmd("aws dynamodb t-item", MISSPELLED_SUBCOMMAND_WITH_MULTIPLE_OPTIONS),
        ] {
            assert!(match_(&command), "{}", command.script);
        }
    }

    #[test]
    fn test_not_match() {
        assert!(!match_(&cmd("aws dynamodb invalid", NO_SUGGESTIONS)));
    }

    #[test]
    fn test_get_new_command() {
        assert_eq!(get_new_command(&cmd("aws dynamdb scan", MISSPELLED_COMMAND)), vec!["aws dynamodb scan"]);
        assert_eq!(get_new_command(&cmd("aws dynamodb scn", MISSPELLED_SUBCOMMAND)), vec!["aws dynamodb scan"]);
        assert_eq!(
            get_new_command(&cmd("aws dynamodb t-item", MISSPELLED_SUBCOMMAND_WITH_MULTIPLE_OPTIONS)),
            vec!["aws dynamodb put-item", "aws dynamodb get-item"]
        );
    }
}
