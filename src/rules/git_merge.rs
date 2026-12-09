//! Port of `thefuck/rules/git_merge.py`.

use crate::prelude::*;

fn match_(command: &Command) -> bool {
    git_support(command, |command| {
        command.script.contains("merge")
            && command.output().contains(" - not something we can merge")
            && command.output().contains("Did you mean this?")
    })
}

fn get_new_command(command: &Command) -> NewCommand {
    git_support(command, |command| {
        let unknown_branch =
            pystr::at(&pyre::findall(r"merge: (.+) - not something we can merge", command.output()), 0).clone();
        let remote_branch = pystr::at(&pyre::findall(r"Did you mean this\?\n\t([^\n]+)", command.output()), 0).clone();
        replace_argument(&command.script, &unknown_branch, &remote_branch).into()
    })
}

pub const RULE: RuleDef = RuleDef::new("git_merge", match_, get_new_command);

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::*;

    const OUTPUT: &str = "merge: local - not something we can merge\n\nDid you mean this?\n\tremote/local";

    #[test]
    fn test_match() {
        assert!(match_(&cmd("git merge test", OUTPUT)));
        assert!(!match_(&cmd("git merge master", "")));
        assert!(!match_(&cmd("ls", OUTPUT)));
    }

    #[test]
    fn test_get_new_command() {
        for (script, new_command) in [
            ("git merge local", "git merge remote/local"),
            ("git merge -m \"test\" local", "git merge -m \"test\" remote/local"),
            ("git merge -m \"test local\" local", "git merge -m \"test local\" remote/local"),
        ] {
            assert_eq!(get_new_command(&cmd(script, OUTPUT)), new_command, "{script}");
        }
    }
}
