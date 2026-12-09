//! Port of `thefuck/rules/composer_not_command.py`.

use crate::prelude::*;

fn match_(command: &Command) -> bool {
    for_app(command, &["composer"], |command| {
        let output = command.output().to_lowercase();
        output.contains("did you mean this?")
            || output.contains("did you mean one of these?")
            || (command.script_parts().iter().any(|p| p == "install") && output.contains("composer require"))
    })
}

fn get_new_command(command: &Command) -> NewCommand {
    let (broken_cmd, new_cmd);
    if command.script_parts().iter().any(|p| p == "install")
        && command.output().to_lowercase().contains("composer require")
    {
        broken_cmd = "install".to_string();
        new_cmd = "require".to_string();
    } else {
        broken_cmd = pystr::at(&pyre::findall("Command \"([^']*)\" is not defined", command.output()), 0).clone();
        let mut candidates = pyre::findall("Did you mean this\\?[^\\n]*\\n\\s*([^\\n]*)", command.output());
        if candidates.is_empty() {
            candidates = pyre::findall("Did you mean one of these\\?[^\\n]*\\n\\s*([^\\n]*)", command.output());
        }
        new_cmd = pystr::strip(pystr::at(&candidates, 0)).to_string();
    }
    replace_argument(&command.script, &broken_cmd, &new_cmd).into()
}

pub const RULE: RuleDef = RuleDef::new("composer_not_command", match_, get_new_command);

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::*;

    // that weird spacing is part of the actual command output
    const COMPOSER_NOT_COMMAND: &str = "\n\n                                    \n  [InvalidArgumentException]        \n  Command \"udpate\" is not defined.  \n  Did you mean this?                \n      update                        \n                                    \n\n\n";

    const COMPOSER_NOT_COMMAND_ONE_OF_THIS: &str = "\n\n                                   \n  [InvalidArgumentException]       \n  Command \"pdate\" is not defined.  \n  Did you mean one of these?       \n      selfupdate                   \n      self-update                  \n      update                       \n                                   \n\n\n";

    const COMPOSER_REQUIRE_INSTEAD_OF_INSTALL: &str =
        "Invalid argument package. Use \"composer require package\" instead to add packages to your composer.json.";

    #[test]
    fn test_match() {
        assert!(match_(&cmd("composer udpate", COMPOSER_NOT_COMMAND)));
        assert!(match_(&cmd("composer pdate", COMPOSER_NOT_COMMAND_ONE_OF_THIS)));
        assert!(match_(&cmd("composer install package", COMPOSER_REQUIRE_INSTEAD_OF_INSTALL)));
        assert!(!match_(&cmd("ls update", COMPOSER_NOT_COMMAND)));
    }

    #[test]
    fn test_get_new_command() {
        assert_eq!(get_new_command(&cmd("composer udpate", COMPOSER_NOT_COMMAND)), "composer update");
        assert_eq!(get_new_command(&cmd("composer pdate", COMPOSER_NOT_COMMAND_ONE_OF_THIS)), "composer selfupdate");
        assert_eq!(
            get_new_command(&cmd("composer install package", COMPOSER_REQUIRE_INSTEAD_OF_INSTALL)),
            "composer require package"
        );
    }
}
