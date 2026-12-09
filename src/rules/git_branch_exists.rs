//! Port of `thefuck/rules/git_branch_exists.py`.

use crate::prelude::*;

fn match_(command: &Command) -> bool {
    git_support(command, |command| {
        command.output().contains("fatal: A branch named '") && command.output().contains("' already exists.")
    })
}

fn get_new_command(command: &Command) -> NewCommand {
    git_support(command, |command| {
        let found = pyre::findall(r"fatal: A branch named '(.+)' already exists.", command.output());
        let branch_name = pystr::at(&found, 0).replace('\'', "\\'");
        let templates: [&[&str]; 5] = [
            &["git branch -d {0}", "git branch {0}"],
            &["git branch -d {0}", "git checkout -b {0}"],
            &["git branch -D {0}", "git branch {0}"],
            &["git branch -D {0}", "git checkout -b {0}"],
            &["git checkout {0}"],
        ];
        let sh = shell();
        templates
            .iter()
            .map(|template| {
                let formatted: Vec<String> = template.iter().map(|t| t.replace("{0}", &branch_name)).collect();
                sh.and_(&formatted.iter().map(String::as_str).collect::<Vec<_>>())
            })
            .collect::<Vec<_>>()
            .into()
    })
}

pub const RULE: RuleDef = RuleDef::new("git_branch_exists", match_, get_new_command);

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::*;

    fn output(src_branch_name: &str) -> String {
        format!("fatal: A branch named '{src_branch_name}' already exists.")
    }

    fn new_command(branch_name: &str) -> Vec<String> {
        [
            "git branch -d {0} && git branch {0}",
            "git branch -d {0} && git checkout -b {0}",
            "git branch -D {0} && git branch {0}",
            "git branch -D {0} && git checkout -b {0}",
            "git checkout {0}",
        ]
        .iter()
        .map(|c| c.replace("{0}", branch_name))
        .collect()
    }

    #[test]
    fn test_match() {
        for (script, src_branch_name) in [
            ("git branch foo", "foo"),
            ("git checkout bar", "bar"),
            ("git checkout -b \"let's-push-this\"", "\"let's-push-this\""),
        ] {
            assert!(match_(&cmd(script, &output(src_branch_name))), "{script}");
        }
    }

    #[test]
    fn test_not_match() {
        for script in ["git branch foo", "git checkout bar", "git checkout -b \"let's-push-this\""] {
            assert!(!match_(&cmd(script, "")), "{script}");
        }
    }

    #[test]
    fn test_get_new_command() {
        for (script, src_branch_name, branch_name) in [
            ("git branch foo", "foo", "foo"),
            ("git checkout bar", "bar", "bar"),
            ("git checkout -b \"let's-push-this\"", "let's-push-this", "let\\'s-push-this"),
        ] {
            assert_eq!(get_new_command(&cmd(script, &output(src_branch_name))), new_command(branch_name), "{script}");
        }
    }
}
