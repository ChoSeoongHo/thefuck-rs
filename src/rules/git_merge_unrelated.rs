//! Port of `thefuck/rules/git_merge_unrelated.py`.

use crate::prelude::*;

fn match_(command: &Command) -> bool {
    git_support(command, |command| {
        command.script.contains("merge") && command.output().contains("fatal: refusing to merge unrelated histories")
    })
}

fn get_new_command(command: &Command) -> NewCommand {
    git_support(command, |command| format!("{} --allow-unrelated-histories", command.script).into())
}

pub const RULE: RuleDef = RuleDef::new("git_merge_unrelated", match_, get_new_command);

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::*;

    const OUTPUT: &str = "fatal: refusing to merge unrelated histories";

    #[test]
    fn test_match() {
        assert!(match_(&cmd("git merge test", OUTPUT)));
        assert!(!match_(&cmd("git merge master", "")));
        assert!(!match_(&cmd("ls", OUTPUT)));
    }

    #[test]
    fn test_get_new_command() {
        for (script, new_command) in [
            ("git merge local", "git merge local --allow-unrelated-histories"),
            ("git merge -m \"test\" local", "git merge -m \"test\" local --allow-unrelated-histories"),
            ("git merge -m \"test local\" local", "git merge -m \"test local\" local --allow-unrelated-histories"),
        ] {
            assert_eq!(get_new_command(&cmd(script, OUTPUT)), new_command, "{script}");
        }
    }
}
