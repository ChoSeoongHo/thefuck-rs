//! Port of `thefuck/rules/git_push.py`.

use crate::prelude::*;

fn match_(command: &Command) -> bool {
    git_support(command, |command| {
        command.script_parts().iter().any(|p| p == "push") && command.output().contains("git push --set-upstream")
    })
}

fn get_upstream_option_index(command_parts: &[String]) -> Option<usize> {
    command_parts.iter().position(|p| p == "--set-upstream").or_else(|| command_parts.iter().position(|p| p == "-u"))
}

fn get_new_command(command: &Command) -> NewCommand {
    git_support(command, |command| {
        // If --set-upstream or -u are passed, remove it and its argument: git's
        // suggestion already includes them.
        let mut command_parts = command.script_parts().to_vec();
        match get_upstream_option_index(&command_parts) {
            Some(index) => {
                command_parts.remove(index);
                // In case of `git push -u` there is no next argument.
                if command_parts.len() > index {
                    command_parts.remove(index);
                }
            }
            None => {
                // Repository and refspec are part of git's suggestion; drop them
                // so they aren't duplicated.
                let push_idx = command_parts
                    .iter()
                    .position(|p| p == "push")
                    .unwrap_or_else(|| panic!("ValueError: 'push' is not in list"))
                    + 1;
                while command_parts.len() > push_idx
                    && pystr::char_at(command_parts.last().expect("non-empty"), 0) != '-'
                {
                    command_parts.pop();
                }
            }
        }
        let found = pyre::findall(r"git push (.*)", command.output());
        let arguments = pystr::strip(&pystr::at(&found, -1).replace('\'', "\\'")).to_string();
        replace_argument(&command_parts.join(" "), "push", &format!("push {arguments}")).into()
    })
}

pub const RULE: RuleDef = RuleDef::new("git_push", match_, get_new_command);

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::*;

    fn output(branch_name: Option<&str>) -> String {
        match branch_name {
            None => String::new(),
            Some(branch) => format!(
                "fatal: The current branch {branch} has no upstream branch.\nTo push the current branch and set the remote as upstream, use\n\n    git push --set-upstream origin {branch}\n\n"
            ),
        }
    }

    const OUTPUT_BITBUCKET: &str = "Total 0 (delta 0), reused 0 (delta 0)
remote:
remote: Create pull request for feature/set-upstream:
remote:   https://bitbucket.org/set-upstream
remote:
To git@bitbucket.org:test.git
   e5e7fbb..700d998  feature/set-upstream -> feature/set-upstream
Branch feature/set-upstream set up to track remote branch feature/set-upstream from origin.
";

    #[test]
    fn test_match() {
        for script in ["git push", "git push origin"] {
            assert!(match_(&cmd(script, &output(Some("master")))), "{script}");
        }
    }

    #[test]
    fn test_match_bitbucket() {
        assert!(!match_(&cmd("git push origin", OUTPUT_BITBUCKET)));
    }

    #[test]
    fn test_not_match() {
        for (script, branch) in [("git push master", None), ("ls", Some("master"))] {
            assert!(!match_(&cmd(script, &output(branch))), "{script}");
        }
    }

    #[test]
    fn test_get_new_command() {
        for (script, branch, new_command) in [
            ("git push", "master", "git push --set-upstream origin master"),
            ("git push master", "master", "git push --set-upstream origin master"),
            ("git push -u", "master", "git push --set-upstream origin master"),
            ("git push -u origin", "master", "git push --set-upstream origin master"),
            ("git push origin", "master", "git push --set-upstream origin master"),
            ("git push --set-upstream origin", "master", "git push --set-upstream origin master"),
            ("git push --quiet", "master", "git push --set-upstream origin master --quiet"),
            ("git push --quiet origin", "master", "git push --set-upstream origin master --quiet"),
            (
                "git -c test=test push --quiet origin",
                "master",
                "git -c test=test push --set-upstream origin master --quiet",
            ),
            ("git push", "test's", "git push --set-upstream origin test\\'s"),
            ("git push --force", "master", "git push --set-upstream origin master --force"),
            ("git push --force-with-lease", "master", "git push --set-upstream origin master --force-with-lease"),
        ] {
            assert_eq!(get_new_command(&cmd(script, &output(Some(branch)))), new_command, "{script}");
        }
    }
}
