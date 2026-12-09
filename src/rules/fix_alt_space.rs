//! Port of `thefuck/rules/fix_alt_space.py`.

use crate::prelude::*;

fn match_(command: &Command) -> bool {
    sudo_support(command, |command| {
        command.output().to_lowercase().contains("command not found") && command.script.contains('\u{a0}')
    })
}

fn get_new_command(command: &Command) -> NewCommand {
    sudo_support(command, |command| command.script.replace('\u{a0}', " ").into())
}

pub const RULE: RuleDef = RuleDef::new("fix_alt_space", match_, get_new_command);

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::*;

    // The character before 'grep' is Alt+Space (U+00A0), which happens frequently
    // on the Mac when typing the pipe character (Alt+7), and holding the Alt
    // key pressed for longer than necessary.
    #[test]
    fn test_match() {
        assert!(match_(&cmd("ps -ef |\u{a0}grep foo", "-bash: \u{a0}grep: command not found")));
        assert!(!match_(&cmd("ps -ef | grep foo", "")));
        assert!(!match_(&cmd("", "")));
    }

    #[test]
    fn plain_spaces_do_not_match() {
        assert!(!match_(&cmd("gradle tasks", "command not found")));
        assert!(!match_(&cmd("sudo ps -ef | grep foo", "-bash: grep: command not found")));
    }

    #[test]
    fn test_get_new_command() {
        assert_eq!(get_new_command(&cmd("ps -ef |\u{a0}grep foo", "")), "ps -ef | grep foo");
    }
}
