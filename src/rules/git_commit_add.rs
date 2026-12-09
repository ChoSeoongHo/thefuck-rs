//! Port of `thefuck/rules/git_commit_add.py`.

use crate::prelude::*;

fn match_(command: &Command) -> bool {
    git_support(command, |command| {
        command.script_parts().iter().any(|p| p == "commit") && command.output().contains("no changes added to commit")
    })
}

fn get_new_command(command: &Command) -> NewCommand {
    // `@eager` wraps `git_support`, so a non-git command (`False`) is not iterable.
    if !is_app(command, &["git", "hub"], 0) {
        panic!("TypeError: 'bool' object is not iterable");
    }
    git_support(command, |command| {
        ["-a", "-p"]
            .iter()
            .map(|opt| replace_argument(&command.script, "commit", &format!("commit {opt}")))
            .collect::<Vec<_>>()
            .into()
    })
}

pub const RULE: RuleDef = RuleDef::new("git_commit_add", match_, get_new_command);

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::*;

    #[test]
    fn test_match() {
        for (script, output) in
            [("git commit -m \"test\"", "no changes added to commit"), ("git commit", "no changes added to commit")]
        {
            assert!(match_(&cmd(script, output)), "{script}");
        }
    }

    #[test]
    fn test_not_match() {
        for (script, output) in [
            ("git commit -m \"test\"", " 1 file changed, 15 insertions(+), 14 deletions(-)"),
            ("git branch foo", ""),
            ("git checkout feature/test_commit", ""),
            ("git push", ""),
        ] {
            assert!(!match_(&cmd(script, output)), "{script}");
        }
    }

    #[test]
    fn test_get_new_command() {
        for (script, new_command) in [
            ("git commit", vec!["git commit -a", "git commit -p"]),
            ("git commit -m \"foo\"", vec!["git commit -a -m \"foo\"", "git commit -p -m \"foo\""]),
        ] {
            assert_eq!(get_new_command(&cmd(script, "")), new_command, "{script}");
        }
    }
}
