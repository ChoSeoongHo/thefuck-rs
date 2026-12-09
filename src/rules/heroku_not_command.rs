//! Port of `thefuck/rules/heroku_not_command.py`.

use crate::prelude::*;

fn match_(command: &Command) -> bool {
    for_app(command, &["heroku"], |command| command.output().contains("Run heroku _ to run"))
}

fn get_new_command(command: &Command) -> NewCommand {
    let found = pyre::findall("Run heroku _ to run ([^.]*)", command.output());
    pystr::at(&found, 0).into()
}

pub const RULE: RuleDef = RuleDef::new("heroku_not_command", match_, get_new_command);

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::*;

    const SUGGEST_OUTPUT: &str = r#"
 ▸    log is not a heroku command.
 ▸    Perhaps you meant logs?
 ▸    Run heroku _ to run heroku logs.
 ▸    Run heroku help for a list of available commands."#;
    #[test]
    fn test_match() {
        assert!(match_(&cmd("heroku log", SUGGEST_OUTPUT)));
    }

    #[test]
    fn test_not_match() {
        assert!(!match_(&cmd("cat log", SUGGEST_OUTPUT)));
    }

    #[test]
    fn test_get_new_command() {
        assert_eq!(get_new_command(&cmd("heroku log", SUGGEST_OUTPUT)), "heroku logs");
    }
}
