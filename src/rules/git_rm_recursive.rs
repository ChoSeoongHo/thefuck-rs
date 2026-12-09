//! Port of `thefuck/rules/git_rm_recursive.py`.

use crate::prelude::*;

fn match_(command: &Command) -> bool {
    git_support(command, |command| {
        command.script.contains(" rm ")
            && command.output().contains("fatal: not removing '")
            && command.output().contains("' recursively without -r")
    })
}

fn get_new_command(command: &Command) -> NewCommand {
    git_support(command, |command| {
        let mut command_parts = command.script_parts().to_vec();
        let index =
            command_parts.iter().position(|p| p == "rm").unwrap_or_else(|| panic!("ValueError: 'rm' is not in list"))
                + 1;
        command_parts.insert(index, "-r".to_string());
        command_parts.join(" ").into()
    })
}

pub const RULE: RuleDef = RuleDef::new("git_rm_recursive", match_, get_new_command);

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::*;

    fn output(target: &str) -> String {
        format!("fatal: not removing '{target}' recursively without -r")
    }

    #[test]
    fn test_match() {
        for (script, target) in [("git rm foo", "foo"), ("git rm foo bar", "foo bar")] {
            assert!(match_(&cmd(script, &output(target))), "{script}");
        }
    }

    #[test]
    fn test_not_match() {
        for script in ["git rm foo", "git rm foo bar"] {
            assert!(!match_(&cmd(script, "")), "{script}");
        }
    }

    #[test]
    fn test_get_new_command() {
        for (script, target, new_command) in
            [("git rm foo", "foo", "git rm -r foo"), ("git rm foo bar", "foo bar", "git rm -r foo bar")]
        {
            assert_eq!(get_new_command(&cmd(script, &output(target))), new_command, "{script}");
        }
    }
}
