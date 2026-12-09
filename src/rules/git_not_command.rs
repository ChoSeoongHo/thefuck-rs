//! Port of `thefuck/rules/git_not_command.py`.

use crate::prelude::*;

fn match_(command: &Command) -> bool {
    git_support(command, |command| {
        command.output().contains(" is not a git command. See 'git --help'.")
            && (command.output().contains("The most similar command") || command.output().contains("Did you mean"))
    })
}

fn get_new_command(command: &Command) -> NewCommand {
    git_support(command, |command| {
        let found = pyre::findall(r"git: '([^']*)' is not a git command", command.output());
        let broken_cmd = pystr::at(&found, 0);
        let matched = get_all_matched_commands(command.output(), &["The most similar command", "Did you mean"]);
        replace_command(command, broken_cmd, &matched).into()
    })
}

pub const RULE: RuleDef = RuleDef::new("git_not_command", match_, get_new_command);

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::*;

    const GIT_NOT_COMMAND: &str = "git: 'brnch' is not a git command. See 'git --help'.

The most similar command is
branch
";
    const GIT_NOT_COMMAND_ONE_OF_THIS: &str = "git: 'st' is not a git command. See 'git --help'.

The most similar commands are
status
reset
stage
stash
stats
";
    const GIT_NOT_COMMAND_CLOSEST: &str = "git: 'tags' is not a git command. See 'git --help'.

The most similar commands are
\tstage
\ttag
";

    #[test]
    fn test_match() {
        assert!(match_(&cmd("git brnch", GIT_NOT_COMMAND)));
        assert!(match_(&cmd("git st", GIT_NOT_COMMAND_ONE_OF_THIS)));
        assert!(!match_(&cmd("ls brnch", GIT_NOT_COMMAND)));
        assert!(!match_(&cmd("git branch", "* master")));
    }

    #[test]
    fn test_get_new_command() {
        assert_eq!(get_new_command(&cmd("git brnch", GIT_NOT_COMMAND)), vec!["git branch"]);
        assert_eq!(
            get_new_command(&cmd("git st", GIT_NOT_COMMAND_ONE_OF_THIS)),
            vec!["git stats", "git stash", "git stage"]
        );
        assert_eq!(get_new_command(&cmd("git tags", GIT_NOT_COMMAND_CLOSEST)), vec!["git tag", "git stage"]);
    }
}
