//! Port of `thefuck/rules/git_push_without_commits.py`.

use crate::prelude::*;

fn match_(command: &Command) -> bool {
    git_support(command, |command| pyre::search(r"src refspec \w+ does not match any", command.output()).is_some())
}

fn get_new_command(command: &Command) -> NewCommand {
    shell().and_(&["git commit -m \"Initial commit\"", &command.script]).into()
}

pub const RULE: RuleDef = RuleDef::new("git_push_without_commits", match_, get_new_command);

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::*;

    const SCRIPT: &str = "git push -u origin master";
    const OUTPUT: &str = "error: src refspec master does not match any\nerror: failed to...";

    #[test]
    fn test_match() {
        assert!(match_(&cmd(SCRIPT, OUTPUT)));
    }

    #[test]
    fn test_not_match() {
        assert!(!match_(&cmd(SCRIPT, "Everything up-to-date")));
    }

    #[test]
    fn test_get_new_command() {
        assert_eq!(
            get_new_command(&cmd(SCRIPT, OUTPUT)),
            "git commit -m \"Initial commit\" && git push -u origin master"
        );
    }
}
