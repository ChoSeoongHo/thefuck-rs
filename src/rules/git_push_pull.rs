//! Port of `thefuck/rules/git_push_pull.py`.

use crate::prelude::*;

fn match_(command: &Command) -> bool {
    git_support(command, |command| {
        command.script.contains("push")
            && command.output().contains("! [rejected]")
            && command.output().contains("failed to push some refs to")
            && (command.output().contains("Updates were rejected because the tip of your current branch is behind")
                || command.output().contains("Updates were rejected because the remote contains work that you do"))
    })
}

fn get_new_command(command: &Command) -> NewCommand {
    git_support(command, |command| {
        shell().and_(&[&replace_argument(&command.script, "push", "pull"), &command.script]).into()
    })
}

pub const RULE: RuleDef = RuleDef::new("git_push_pull", match_, get_new_command);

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
    const GIT_ERR2: &str = "
To /tmp/foo
 ! [rejected]        master -> master (non-fast-forward)
 error: failed to push some refs to '/tmp/bar'
hint: Updates were rejected because the remote contains work that you do
hint: not have locally. This is usually caused by another repository pushing
hint: to the same ref. You may want to first integrate the remote changes
hint: (e.g., 'git pull ...') before pushing again.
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
        for (script, output) in [
            ("git push", GIT_ERR),
            ("git push nvbn", GIT_ERR),
            ("git push nvbn master", GIT_ERR),
            ("git push", GIT_ERR2),
            ("git push nvbn", GIT_ERR2),
            ("git push nvbn master", GIT_ERR2),
        ] {
            assert!(match_(&cmd(script, output)), "{script}");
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
        for (script, output, new_command) in [
            ("git push", GIT_ERR, "git pull && git push"),
            ("git push nvbn", GIT_ERR, "git pull nvbn && git push nvbn"),
            ("git push nvbn master", GIT_ERR, "git pull nvbn master && git push nvbn master"),
            ("git push", GIT_ERR2, "git pull && git push"),
            ("git push nvbn", GIT_ERR2, "git pull nvbn && git push nvbn"),
            ("git push nvbn master", GIT_ERR2, "git pull nvbn master && git push nvbn master"),
        ] {
            assert_eq!(get_new_command(&cmd(script, output)), new_command, "{script}");
        }
    }
}
