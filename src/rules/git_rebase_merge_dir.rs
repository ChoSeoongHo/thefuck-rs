//! Port of `thefuck/rules/git_rebase_merge_dir.py`.

use crate::prelude::*;

fn match_(command: &Command) -> bool {
    git_support(command, |command| {
        command.script.contains(" rebase")
            && command.output().contains("It seems that there is already a rebase-merge directory")
            && command.output().contains("I wonder if you are in the middle of another rebase")
    })
}

fn get_new_command(command: &Command) -> NewCommand {
    git_support(command, |command| {
        let mut command_list: Vec<String> = ["git rebase --continue", "git rebase --abort", "git rebase --skip"]
            .iter()
            .map(|s| s.to_string())
            .collect();
        let lines: Vec<&str> = command.output().split('\n').collect();
        command_list.push(pystr::strip(pystr::at(&lines, -4)).to_string());
        get_close_matches_with(&command.script, &command_list, Some(4), 0.0).into()
    })
}

pub const RULE: RuleDef = RuleDef::new("git_rebase_merge_dir", match_, get_new_command);

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::*;

    const OUTPUT: &str = "\n\nIt seems that there is already a rebase-merge directory, and\n\
I wonder if you are in the middle of another rebase.  If that is the\n\
case, please try\n\
\tgit rebase (--continue | --abort | --skip)\n\
If that is not the case, please\n\
\trm -fr \"/foo/bar/baz/egg/.git/rebase-merge\"\n\
and run me again.  I am stopping in case you still have something\n\
valuable there.\n";

    #[test]
    fn test_match() {
        for script in ["git rebase master", "git rebase -skip", "git rebase"] {
            assert!(match_(&cmd(script, OUTPUT)), "{script}");
        }
    }

    #[test]
    fn test_not_match() {
        for script in ["git rebase master", "git rebase -abort"] {
            assert!(!match_(&cmd(script, "")), "{script}");
        }
    }

    #[test]
    fn test_get_new_command() {
        for (script, result) in [
            (
                "git rebase master",
                [
                    "git rebase --abort",
                    "git rebase --skip",
                    "git rebase --continue",
                    "rm -fr \"/foo/bar/baz/egg/.git/rebase-merge\"",
                ],
            ),
            (
                "git rebase -skip",
                [
                    "git rebase --skip",
                    "git rebase --abort",
                    "git rebase --continue",
                    "rm -fr \"/foo/bar/baz/egg/.git/rebase-merge\"",
                ],
            ),
            (
                "git rebase",
                [
                    "git rebase --skip",
                    "git rebase --abort",
                    "git rebase --continue",
                    "rm -fr \"/foo/bar/baz/egg/.git/rebase-merge\"",
                ],
            ),
        ] {
            assert_eq!(get_new_command(&cmd(script, OUTPUT)), result, "{script}");
        }
    }
}
