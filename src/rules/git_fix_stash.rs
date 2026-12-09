//! Port of `thefuck/rules/git_fix_stash.py`.

use crate::prelude::*;

fn match_(command: &Command) -> bool {
    git_support(command, |command| {
        let parts = command.script_parts();
        if parts.len() > 1 { parts[1] == "stash" && command.output().contains("usage:") } else { false }
    })
}

// git's output here is too complicated to be parsed (see the test file)
const STASH_COMMANDS: [&str; 8] = ["apply", "branch", "clear", "drop", "list", "pop", "save", "show"];

fn get_new_command(command: &Command) -> NewCommand {
    git_support(command, |command| {
        let stash_cmd = pystr::at(command.script_parts(), 2).clone();
        match get_closest_opt(&stash_cmd, &STASH_COMMANDS, 0.6, false) {
            Some(fixed) => replace_argument(&command.script, &stash_cmd, &fixed).into(),
            None => {
                let mut cmd = command.script_parts().to_vec();
                cmd.insert(2, "save".to_string());
                cmd.join(" ").into()
            }
        }
    })
}

pub const RULE: RuleDef = RuleDef::new("git_fix_stash", match_, get_new_command);

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::*;

    const GIT_STASH_ERR: &str = "
usage: git stash list [<options>]
   or: git stash show [<stash>]
   or: git stash drop [-q|--quiet] [<stash>]
   or: git stash ( pop | apply ) [--index] [-q|--quiet] [<stash>]
   or: git stash branch <branchname> [<stash>]
   or: git stash [save [--patch] [-k|--[no-]keep-index] [-q|--quiet]
\t\t       [-u|--include-untracked] [-a|--all] [<message>]]
   or: git stash clear
";

    #[test]
    fn test_match() {
        for wrong in ["git stash opp", "git stash Some message", "git stash saev Some message"] {
            assert!(match_(&cmd(wrong, GIT_STASH_ERR)), "{wrong}");
        }
    }

    #[test]
    fn test_not_match() {
        assert!(!match_(&cmd("git", GIT_STASH_ERR)));
    }

    #[test]
    fn test_get_new_command() {
        for (wrong, fixed) in [
            ("git stash opp", "git stash pop"),
            ("git stash Some message", "git stash save Some message"),
            ("git stash saev Some message", "git stash save Some message"),
        ] {
            assert_eq!(get_new_command(&cmd(wrong, GIT_STASH_ERR)), fixed, "{wrong}");
        }
    }
}
