//! Port of `thefuck/rules/git_flag_after_filename.py`.

use crate::prelude::*;

const ERROR_PATTERN: &str = "fatal: bad flag '(.*?)' used after filename";
const ERROR_PATTERN2: &str = "fatal: option '(.*?)' must come before non-option arguments";

fn search(output: &str) -> Option<pyre::Match<'_>> {
    pyre::search(ERROR_PATTERN, output).or_else(|| pyre::search(ERROR_PATTERN2, output))
}

fn match_(command: &Command) -> bool {
    git_support(command, |command| search(command.output()).is_some())
}

fn get_new_command(command: &Command) -> NewCommand {
    git_support(command, |command| {
        let mut command_parts = command.script_parts().to_vec();

        let bad_flag = search(command.output())
            .unwrap_or_else(|| panic!("AttributeError: 'NoneType' object has no attribute 'group'"))
            .at(1)
            .to_string();
        let bad_flag_index = command_parts
            .iter()
            .position(|p| *p == bad_flag)
            .unwrap_or_else(|| panic!("ValueError: '{bad_flag}' is not in list"));

        let mut filename_index = None;
        for index in (0..bad_flag_index).rev() {
            if pystr::char_at(&command_parts[index], 0) != '-' {
                filename_index = Some(index);
                break;
            }
        }
        let filename_index = filename_index.unwrap_or_else(|| {
            panic!("UnboundLocalError: cannot access local variable 'filename_index' where it is not associated with a value")
        });

        command_parts.swap(bad_flag_index, filename_index);
        command_parts.join(" ").into()
    })
}

pub const RULE: RuleDef = RuleDef::new("git_flag_after_filename", match_, get_new_command);

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::*;

    fn commands() -> Vec<Command> {
        vec![
            cmd("git log README.md -p", "fatal: bad flag '-p' used after filename"),
            cmd("git log README.md -p CONTRIBUTING.md", "fatal: bad flag '-p' used after filename"),
            cmd("git log -p README.md --name-only", "fatal: bad flag '--name-only' used after filename"),
            cmd("git log README.md -p", "fatal: option '-p' must come before non-option arguments"),
            cmd("git log README.md -p CONTRIBUTING.md", "fatal: option '-p' must come before non-option arguments"),
            cmd(
                "git log -p README.md --name-only",
                "fatal: option '--name-only' must come before non-option arguments",
            ),
        ]
    }

    #[test]
    fn test_match() {
        for command in commands() {
            assert!(match_(&command), "{command}");
        }
    }

    #[test]
    fn test_not_match() {
        for script in ["git log README.md", "git log -p README.md"] {
            assert!(!match_(&cmd(script, "")), "{script}");
        }
    }

    #[test]
    fn test_get_new_command() {
        let results = [
            "git log -p README.md",
            "git log -p README.md CONTRIBUTING.md",
            "git log -p --name-only README.md",
            "git log -p README.md",
            "git log -p README.md CONTRIBUTING.md",
            "git log -p --name-only README.md",
        ];
        for (command, result) in commands().iter().zip(results) {
            assert_eq!(get_new_command(command), result, "{command}");
        }
    }
}
