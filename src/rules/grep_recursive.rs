//! Port of `thefuck/rules/grep_recursive.py`.

use crate::prelude::*;

fn match_(command: &Command) -> bool {
    for_app(command, &["grep"], |command| command.output().to_lowercase().contains("is a directory"))
}

fn get_new_command(command: &Command) -> NewCommand {
    format!("grep -r {}", pystr::slice(&command.script, Some(5), None)).into()
}

pub const RULE: RuleDef = RuleDef::new("grep_recursive", match_, get_new_command);

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::*;

    #[test]
    fn test_match() {
        assert!(match_(&cmd("grep blah .", "grep: .: Is a directory")));
        assert!(match_(&cmd("grep café .", "grep: .: Is a directory")));
        assert!(!match_(&cmd("", "")));
    }

    #[test]
    fn test_get_new_command() {
        assert_eq!(get_new_command(&cmd("grep blah .", "")), "grep -r blah .");
        assert_eq!(get_new_command(&cmd("grep café .", "")), "grep -r café .");
    }
}
