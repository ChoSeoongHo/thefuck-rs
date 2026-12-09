//! Port of `thefuck/rules/git_lfs_mistype.py`.

use crate::prelude::*;

fn match_(command: &Command) -> bool {
    git_support(command, |command| command.script.contains("lfs") && command.output().contains("Did you mean this?"))
}

fn get_new_command(command: &Command) -> NewCommand {
    git_support(command, |command| {
        let found = pyre::findall(r#"Error: unknown command "([^"]*)" for "git-lfs""#, command.output());
        let broken_cmd = pystr::at(&found, 0);
        let matched = get_all_matched_commands(command.output(), &["Did you mean", " for usage."]);
        replace_command(command, broken_cmd, &matched).into()
    })
}

pub const RULE: RuleDef = RuleDef::new("git_lfs_mistype", match_, get_new_command);

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::*;

    const MISTYPE_RESPONSE: &str = "
Error: unknown command \"evn\" for \"git-lfs\"

Did you mean this?
        env
        ext

Run 'git-lfs --help' for usage.
    ";

    #[test]
    fn test_match() {
        assert!(match_(&cmd("git lfs evn", MISTYPE_RESPONSE)));
        assert!(!match_(&cmd("git lfs env", "bash: git: command not found")));
        assert!(!match_(&cmd("docker lfs env", MISTYPE_RESPONSE)));
    }

    #[test]
    fn test_get_new_command() {
        assert_eq!(get_new_command(&cmd("git lfs evn", MISTYPE_RESPONSE)), vec!["git lfs env", "git lfs ext"]);
    }
}
