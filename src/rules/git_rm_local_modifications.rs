//! Port of `thefuck/rules/git_rm_local_modifications.py`.

use crate::prelude::*;

fn match_(command: &Command) -> bool {
    git_support(command, |command| {
        command.script.contains(" rm ")
            && command.output().contains("error: the following file has local modifications")
            && command.output().contains("use --cached to keep the file, or -f to force removal")
    })
}

fn get_new_command(command: &Command) -> NewCommand {
    git_support(command, |command| {
        let mut command_parts = command.script_parts().to_vec();
        let index =
            command_parts.iter().position(|p| p == "rm").unwrap_or_else(|| panic!("ValueError: 'rm' is not in list"))
                + 1;
        command_parts.insert(index, "--cached".to_string());
        let mut command_list = vec![command_parts.join(" ")];
        command_parts[index] = "-f".to_string();
        command_list.push(command_parts.join(" "));
        command_list.into()
    })
}

pub const RULE: RuleDef = RuleDef::new("git_rm_local_modifications", match_, get_new_command);

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::*;

    fn output(target: &str) -> String {
        format!(
            "error: the following file has local modifications:\n    {target}\n(use --cached to keep the file, or -f to force removal)"
        )
    }

    #[test]
    fn test_match() {
        for (script, target) in [("git rm foo", "foo"), ("git rm foo bar", "bar")] {
            assert!(match_(&cmd(script, &output(target))), "{script}");
        }
    }

    #[test]
    fn test_not_match() {
        for script in ["git rm foo", "git rm foo bar", "git rm"] {
            assert!(!match_(&cmd(script, "")), "{script}");
        }
    }

    #[test]
    fn test_get_new_command() {
        for (script, target, new_command) in [
            ("git rm foo", "foo", vec!["git rm --cached foo", "git rm -f foo"]),
            ("git rm foo bar", "bar", vec!["git rm --cached foo bar", "git rm -f foo bar"]),
        ] {
            assert_eq!(get_new_command(&cmd(script, &output(target))), new_command, "{script}");
        }
    }
}
