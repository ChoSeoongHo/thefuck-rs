//! Port of `thefuck/rules/git_pull.py`.

use crate::prelude::*;

fn match_(command: &Command) -> bool {
    git_support(command, |command| command.script.contains("pull") && command.output().contains("set-upstream"))
}

fn get_new_command(command: &Command) -> NewCommand {
    git_support(command, |command| {
        let lines: Vec<&str> = command.output().split('\n').collect();
        let line = pystr::strip(pystr::at(&lines, -3));
        let branch = line.split(' ').next_back().expect("split yields an item");
        let set_upstream = line.replace("<remote>", "origin").replace("<branch>", branch);
        shell().and_(&[&set_upstream, &command.script]).into()
    })
}

pub const RULE: RuleDef = RuleDef::new("git_pull", match_, get_new_command);

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::*;

    const OUTPUT: &str = "There is no tracking information for the current branch.
Please specify which branch you want to merge with.
See git-pull(1) for details

    git pull <remote> <branch>

If you wish to set tracking information for this branch you can do so with:

    git branch --set-upstream-to=<remote>/<branch> master

";

    #[test]
    fn test_match() {
        assert!(match_(&cmd("git pull", OUTPUT)));
        assert!(!match_(&cmd("git pull", "")));
        assert!(!match_(&cmd("ls", OUTPUT)));
    }

    #[test]
    fn test_get_new_command() {
        assert_eq!(
            get_new_command(&cmd("git pull", OUTPUT)),
            "git branch --set-upstream-to=origin/master master && git pull"
        );
    }
}
