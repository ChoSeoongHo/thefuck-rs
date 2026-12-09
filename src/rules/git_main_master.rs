//! Port of `thefuck/rules/git_main_master.py`.

use crate::prelude::*;

fn match_(command: &Command) -> bool {
    git_support(command, |command| command.output().contains("'master'") || command.output().contains("'main'"))
}

fn get_new_command(command: &Command) -> NewCommand {
    git_support(command, |command| {
        if command.output().contains("'master'") {
            return command.script.replace("master", "main").into();
        }
        command.script.replace("main", "master").into()
    })
}

pub const RULE: RuleDef = RuleDef { priority: 1200, ..RuleDef::new("git_main_master", match_, get_new_command) };

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::*;

    fn output(branch_name: &str) -> String {
        if branch_name.is_empty() {
            return String::new();
        }
        format!("error: pathspec '{branch_name}' did not match any file(s) known to git")
    }

    #[test]
    fn test_match() {
        for (script, branch_name) in
            [("git checkout main", "main"), ("git checkout master", "master"), ("git show main", "main")]
        {
            assert!(match_(&cmd(script, &output(branch_name))), "{script}");
        }
    }

    #[test]
    fn test_not_match() {
        for (script, branch_name) in
            [("git checkout master", ""), ("git checkout main", ""), ("git checkout wibble", "wibble")]
        {
            assert!(!match_(&cmd(script, &output(branch_name))), "{script}");
        }
    }

    #[test]
    fn test_get_new_command() {
        for (script, branch_name, new_command) in [
            ("git checkout main", "main", "git checkout master"),
            ("git checkout master", "master", "git checkout main"),
            ("git checkout wibble", "wibble", "git checkout wibble"),
        ] {
            assert_eq!(get_new_command(&cmd(script, &output(branch_name))), new_command, "{script}");
        }
    }

    #[test]
    fn test_priority() {
        assert_eq!(RULE.priority, 1200);
    }
}
