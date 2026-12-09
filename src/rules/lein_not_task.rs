//! Port of `thefuck/rules/lein_not_task.py`.

use crate::prelude::*;

fn match_(command: &Command) -> bool {
    sudo_support(command, |command| {
        for_app(command, &["lein"], |command| {
            command.script.starts_with("lein")
                && command.output().contains("is not a task. See 'lein help'")
                && command.output().contains("Did you mean this?")
        })
    })
}

fn get_new_command(command: &Command) -> NewCommand {
    sudo_support(command, |command| {
        let found = pyre::findall(r"'([^']*)' is not a task", command.output());
        let broken_cmd = pystr::at(&found, 0);
        let new_cmds = get_all_matched_commands(command.output(), &["Did you mean this?"]);
        replace_command(command, broken_cmd, &new_cmds).into()
    })
}

pub const RULE: RuleDef = RuleDef::new("lein_not_task", match_, get_new_command);

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::*;

    const IS_NOT_TASK: &str =
        "'rpl' is not a task. See 'lein help'.\n\nDid you mean this?\n         repl\n         jar\n";

    #[test]
    fn test_match() {
        assert!(match_(&cmd("lein rpl", IS_NOT_TASK)));
        assert!(!match_(&cmd("ls", IS_NOT_TASK)));
    }

    #[test]
    fn test_get_new_command() {
        assert_eq!(
            get_new_command(&cmd("lein rpl --help", IS_NOT_TASK)),
            NewCommand::from(vec!["lein repl --help", "lein jar --help"])
        );
    }
}
