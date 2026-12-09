//! Port of `thefuck/rules/missing_space_before_subcommand.py`.

use crate::prelude::*;

fn get_executable(script_part: &str) -> Option<String> {
    memoize("rules.missing_space_before_subcommand._get_executable", script_part, || {
        get_all_executables()
            .into_iter()
            .find(|executable| pystr::len(executable) > 1 && script_part.starts_with(executable.as_str()))
    })
}

fn match_(command: &Command) -> bool {
    let first = pystr::at(command.script_parts(), 0);
    !get_all_executables().contains(first) && get_executable(first).is_some_and(|e| !e.is_empty())
}

fn get_new_command(command: &Command) -> NewCommand {
    let executable = get_executable(pystr::at(command.script_parts(), 0))
        .unwrap_or_else(|| panic!("TypeError: replace() argument 1 must be str, not None"));
    command.script.replacen(&executable, &format!("{executable} "), 1).into()
}

pub const RULE: RuleDef =
    RuleDef { priority: 4000, ..RuleDef::new("missing_space_before_subcommand", match_, get_new_command) };

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::*;

    fn setup() {
        mock_executables(&["git", "ls", "npm", "w", "watch"]);
    }

    #[test]
    fn test_match() {
        setup();
        for script in ["gitbranch", "ls-la", "npminstall", "watchls"] {
            assert!(match_(&cmd(script, "")), "{script}");
        }
    }

    #[test]
    fn test_not_match() {
        setup();
        for script in ["git branch", "vimfile"] {
            assert!(!match_(&cmd(script, "")), "{script}");
        }
    }

    #[test]
    fn test_get_new_command() {
        setup();
        for (script, result) in [
            ("gitbranch", "git branch"),
            ("ls-la", "ls -la"),
            ("npminstall webpack", "npm install webpack"),
            ("watchls", "watch ls"),
        ] {
            assert_eq!(get_new_command(&cmd(script, "")), result, "{script}");
        }
    }
}
