//! Port of `thefuck/rules/yarn_command_replaced.py`.

use crate::prelude::*;

const REGEX: &str = r#"Run "(.*)" instead"#;

fn match_(command: &Command) -> bool {
    for_app_at_least(command, &["yarn"], 1, |command| !pyre::findall(REGEX, command.output()).is_empty())
}

fn get_new_command(command: &Command) -> NewCommand {
    let found = pyre::findall(REGEX, command.output());
    pystr::at(&found, 0).clone().into()
}

pub const RULE: RuleDef = RuleDef::new("yarn_command_replaced", match_, get_new_command);

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::*;

    fn output(package: &str) -> String {
        format!(
            "error `install` has been replaced with `add` to add new dependencies. Run \"yarn add {package}\" instead."
        )
    }

    #[test]
    fn test_match() {
        for package in ["redux", "moment", "lodash"] {
            assert!(match_(&cmd(&format!("yarn install {package}"), &output(package))), "{package}");
        }
    }

    #[test]
    fn test_not_match() {
        assert!(!match_(&cmd("yarn install", "")));
    }

    #[test]
    fn test_get_new_command() {
        for package in ["redux", "moment", "lodash"] {
            assert_eq!(
                get_new_command(&cmd(&format!("yarn install {package}"), &output(package))),
                format!("yarn add {package}"),
                "{package}"
            );
        }
    }
}
