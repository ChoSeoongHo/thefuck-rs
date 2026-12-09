//! Port of `thefuck/rules/has_exists_script.py`.

use crate::prelude::*;

fn match_(command: &Command) -> bool {
    sudo_support(command, |command| {
        !command.script_parts().is_empty()
            && os::exists(&command.script_parts()[0])
            && command.output().contains("command not found")
    })
}

fn get_new_command(command: &Command) -> NewCommand {
    sudo_support(command, |command| format!("./{}", command.script).into())
}

pub const RULE: RuleDef = RuleDef::new("has_exists_script", match_, get_new_command);

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::*;

    #[test]
    fn test_match() {
        mock_exists(|_| true);
        assert!(match_(&cmd("main", "main: command not found")));
        assert!(match_(&cmd("main --help", "main: command not found")));
        assert!(!match_(&cmd("main", "")));

        mock_exists(|_| false);
        assert!(!match_(&cmd("main", "main: command not found")));
    }

    #[test]
    fn test_get_new_command() {
        assert_eq!(get_new_command(&cmd("main --help", "")), "./main --help");
    }
}
