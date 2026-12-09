//! Port of `thefuck/rules/git_add_force.py`.

use crate::prelude::*;

fn match_(command: &Command) -> bool {
    git_support(command, |command| {
        command.script_parts().iter().any(|p| p == "add")
            && command.output().contains("Use -f if you really want to add them.")
    })
}

fn get_new_command(command: &Command) -> NewCommand {
    git_support(command, |command| replace_argument(&command.script, "add", "add --force").into())
}

pub const RULE: RuleDef = RuleDef::new("git_add_force", match_, get_new_command);

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::*;

    const OUTPUT: &str = "The following paths are ignored by one of your .gitignore files:\ndist/app.js\ndist/background.js\ndist/options.js\nUse -f if you really want to add them.\n";

    #[test]
    fn test_match() {
        assert!(match_(&cmd("git add dist/*.js", OUTPUT)));
        assert!(!match_(&cmd("git add dist/*.js", "")));
    }

    #[test]
    fn test_get_new_command() {
        assert_eq!(get_new_command(&cmd("git add dist/*.js", OUTPUT)), "git add --force dist/*.js");
    }
}
