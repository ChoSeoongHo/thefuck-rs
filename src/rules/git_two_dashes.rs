//! Port of `thefuck/rules/git_two_dashes.py`.

use crate::prelude::*;

fn match_(command: &Command) -> bool {
    git_support(command, |command| {
        command.output().contains("error: did you mean `") && command.output().contains("` (with two dashes ?)")
    })
}

fn get_new_command(command: &Command) -> NewCommand {
    git_support(command, |command| {
        let pieces: Vec<&str> = command.output().split('`').collect();
        let to = *pystr::at(&pieces, 1);
        replace_argument(&command.script, &pystr::slice(to, Some(1), None), to).into()
    })
}

pub const RULE: RuleDef = RuleDef::new("git_two_dashes", match_, get_new_command);

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::*;

    fn output(flag: &str) -> String {
        format!("error: did you mean `{flag}` (with two dashes ?)")
    }

    #[test]
    fn test_match() {
        for (script, flag) in [
            ("git add -patch", "--patch"),
            ("git checkout -patch", "--patch"),
            ("git commit -amend", "--amend"),
            ("git push -tags", "--tags"),
            ("git rebase -continue", "--continue"),
        ] {
            assert!(match_(&cmd(script, &output(flag))), "{script}");
        }
    }

    #[test]
    fn test_not_match() {
        for script in [
            "git add --patch",
            "git checkout --patch",
            "git commit --amend",
            "git push --tags",
            "git rebase --continue",
        ] {
            assert!(!match_(&cmd(script, "")), "{script}");
        }
    }

    #[test]
    fn test_get_new_command() {
        for (script, flag, expected) in [
            ("git add -patch", "--patch", "git add --patch"),
            ("git checkout -patch", "--patch", "git checkout --patch"),
            ("git checkout -patch", "--patch", "git checkout --patch"),
            ("git init -bare", "--bare", "git init --bare"),
            ("git commit -amend", "--amend", "git commit --amend"),
            ("git push -tags", "--tags", "git push --tags"),
            ("git rebase -continue", "--continue", "git rebase --continue"),
        ] {
            assert_eq!(get_new_command(&cmd(script, &output(flag))), expected, "{script}");
        }
    }
}
