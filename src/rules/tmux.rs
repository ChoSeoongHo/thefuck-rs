//! Port of `thefuck/rules/tmux.py`.

use crate::prelude::*;

fn match_(command: &Command) -> bool {
    for_app(command, &["tmux"], |command| {
        command.output().contains("ambiguous command:") && command.output().contains("could be:")
    })
}

fn get_new_command(command: &Command) -> NewCommand {
    let cmd = pyre::match_(r"ambiguous command: (.*), could be: (.*)", command.output())
        .unwrap_or_else(|| panic!("AttributeError: 'NoneType' object has no attribute 'group'"));

    let old_cmd = cmd.at(1);
    let suggestions: Vec<String> = cmd.at(2).split(',').map(|c| pystr::strip(c).to_string()).collect();

    replace_command(command, old_cmd, &suggestions).into()
}

pub const RULE: RuleDef = RuleDef::new("tmux", match_, get_new_command);

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::*;

    const TMUX_AMBIGUOUS: &str = "ambiguous command: list, could be: list-buffers, list-clients, list-commands, list-keys, list-panes, list-sessions, list-windows";

    #[test]
    fn test_match() {
        assert!(match_(&cmd("tmux list", TMUX_AMBIGUOUS)));
    }

    #[test]
    fn test_get_new_command() {
        assert_eq!(
            get_new_command(&cmd("tmux list", TMUX_AMBIGUOUS)),
            vec!["tmux list-keys", "tmux list-panes", "tmux list-windows"]
        );
    }
}
