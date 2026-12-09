//! Port of `thefuck/rules/git_branch_0flag.py`.

use crate::prelude::*;

fn first_0flag(script_parts: &[String]) -> Option<String> {
    memoize("git_branch_0flag.first_0flag", &format!("{script_parts:?}"), || {
        script_parts.iter().find(|p| pystr::len(p) == 2 && p.starts_with('0')).cloned()
    })
}

fn match_(command: &Command) -> bool {
    git_support(command, |command| {
        pystr::at(command.script_parts(), 1) == "branch" && first_0flag(command.script_parts()).is_some()
    })
}

fn get_new_command(command: &Command) -> NewCommand {
    git_support(command, |command| {
        let branch_name = first_0flag(command.script_parts())
            .unwrap_or_else(|| panic!("AttributeError: 'NoneType' object has no attribute 'replace'"));
        let fixed_flag = branch_name.replace('0', "-");
        let fixed_script = command.script.replace(&branch_name, &fixed_flag);
        if command.output().contains("A branch named '") && command.output().contains("' already exists.") {
            let delete_branch = format!("git branch -D {branch_name}");
            return shell().and_(&[&delete_branch, &fixed_script]).into();
        }
        fixed_script.into()
    })
}

pub const RULE: RuleDef = RuleDef::new("git_branch_0flag", match_, get_new_command);

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::*;

    const OUTPUT_BRANCH_EXISTS: &str = "fatal: A branch named 'bar' already exists.";
    const OUTPUT_NOT_VALID_OBJECT: &str = "fatal: Not a valid object name: 'bar'.";

    #[test]
    fn test_match() {
        for script in [
            "git branch 0a",
            "git branch 0d",
            "git branch 0f",
            "git branch 0r",
            "git branch 0v",
            "git branch 0d foo",
            "git branch 0D foo",
        ] {
            assert!(match_(&cmd(script, OUTPUT_BRANCH_EXISTS)), "{script}");
        }
    }

    #[test]
    fn test_not_match() {
        for script in ["git branch -a", "git branch -r", "git branch -v", "git branch -d foo", "git branch -D foo"] {
            assert!(!match_(&cmd(script, "")), "{script}");
        }
    }

    #[test]
    fn test_get_new_command_branch_exists() {
        for (script, new_command) in [
            ("git branch 0a", "git branch -D 0a && git branch -a"),
            ("git branch 0v", "git branch -D 0v && git branch -v"),
            ("git branch 0d foo", "git branch -D 0d && git branch -d foo"),
            ("git branch 0D foo", "git branch -D 0D && git branch -D foo"),
            ("git branch 0l 'maint-*'", "git branch -D 0l && git branch -l 'maint-*'"),
            ("git branch 0u upstream", "git branch -D 0u && git branch -u upstream"),
        ] {
            assert_eq!(get_new_command(&cmd(script, OUTPUT_BRANCH_EXISTS)), new_command, "{script}");
        }
    }

    #[test]
    fn test_get_new_command_not_valid_object() {
        for (script, new_command) in [
            ("git branch 0l 'maint-*'", "git branch -l 'maint-*'"),
            ("git branch 0u upstream", "git branch -u upstream"),
        ] {
            assert_eq!(get_new_command(&cmd(script, OUTPUT_NOT_VALID_OBJECT)), new_command, "{script}");
        }
    }
}
