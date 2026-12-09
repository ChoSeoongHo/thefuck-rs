//! Port of `thefuck/rules/ls_all.py`.

use crate::prelude::*;

fn match_(command: &Command) -> bool {
    for_app(command, &["ls"], |command| pystr::strip(command.output()).is_empty())
}

fn get_new_command(command: &Command) -> NewCommand {
    let mut parts = vec!["ls".to_string(), "-A".to_string()];
    parts.extend_from_slice(pystr::tail(command.script_parts(), 1));
    parts.join(" ").into()
}

pub const RULE: RuleDef = RuleDef::new("ls_all", match_, get_new_command);

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::*;

    #[test]
    fn test_match() {
        assert!(match_(&cmd("ls", "")));
        assert!(!match_(&cmd("ls", "file.py\n")));
    }

    #[test]
    fn test_get_new_command() {
        assert_eq!(get_new_command(&cmd("ls empty_dir", "")), "ls -A empty_dir");
        assert_eq!(get_new_command(&cmd("ls", "")), "ls -A");
    }
}
