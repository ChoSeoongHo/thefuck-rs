//! Port of `thefuck/rules/git_push_force.py`.

use crate::prelude::*;

fn match_(command: &Command) -> bool {
    git_support(command, |command| {
        command.script.contains("push")
            && command.output().contains("! [rejected]")
            && command.output().contains("failed to push some refs to")
            && command.output().contains("Updates were rejected because the tip of your current branch is behind")
    })
}

fn get_new_command(command: &Command) -> NewCommand {
    git_support(command, |command| replace_argument(&command.script, "push", "push --force-with-lease").into())
}

fn enabled_by_default() -> bool {
    false
}

pub const RULE: RuleDef = RuleDef { enabled_by_default, ..RuleDef::new("git_push_force", match_, get_new_command) };

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::*;

    const GIT_ERR: &str = "
To /tmp/foo
 ! [rejected]        master -> master (non-fast-forward)
 error: failed to push some refs to '/tmp/bar'
 hint: Updates were rejected because the tip of your current branch is behind
 hint: its remote counterpart. Integrate the remote changes (e.g.
 hint: 'git pull ...') before pushing again.
 hint: See the 'Note about fast-forwards' in 'git push --help' for details.
";
    const GIT_UPTODATE: &str = "Everything up-to-date";
    const GIT_OK: &str = "
Counting objects: 3, done.
Delta compression using up to 4 threads.
Compressing objects: 100% (2/2), done.
Writing objects: 100% (3/3), 282 bytes | 0 bytes/s, done.
Total 3 (delta 0), reused 0 (delta 0)
To /tmp/bar
   514eed3..f269c79  master -> master
";

    #[test]
    fn test_match() {
        for script in ["git push", "git push nvbn", "git push nvbn master"] {
            assert!(match_(&cmd(script, GIT_ERR)), "{script}");
        }
    }

    #[test]
    fn test_not_match() {
        for (script, output) in [
            ("git push", GIT_OK),
            ("git push", GIT_UPTODATE),
            ("git push nvbn", GIT_OK),
            ("git push nvbn master", GIT_UPTODATE),
            ("git push nvbn", GIT_OK),
            ("git push nvbn master", GIT_UPTODATE),
        ] {
            assert!(!match_(&cmd(script, output)), "{script}");
        }
    }

    #[test]
    fn test_get_new_command() {
        for (script, output) in [
            ("git push", "git push --force-with-lease"),
            ("git push nvbn", "git push --force-with-lease nvbn"),
            ("git push nvbn master", "git push --force-with-lease nvbn master"),
        ] {
            assert_eq!(get_new_command(&cmd(script, GIT_ERR)), output, "{script}");
        }
    }

    #[test]
    fn disabled_by_default() {
        assert!(!(RULE.enabled_by_default)());
    }
}
