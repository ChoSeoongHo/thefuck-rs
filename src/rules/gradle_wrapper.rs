//! Port of `thefuck/rules/gradle_wrapper.py`.

use crate::prelude::*;

fn match_(command: &Command) -> bool {
    for_app(command, &["gradle"], |command| {
        which(pystr::at(command.script_parts(), 0)).is_none()
            && command.output().contains("not found")
            && os::is_file("gradlew")
    })
}

fn get_new_command(command: &Command) -> NewCommand {
    format!("./gradlew {}", pystr::tail(command.script_parts(), 1).join(" ")).into()
}

pub const RULE: RuleDef = RuleDef::new("gradle_wrapper", match_, get_new_command);

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::*;

    #[test]
    fn test_match() {
        for (script, output) in [("gradle tasks", "gradle: not found"), ("gradle build", "gradle: not found")] {
            mock_is_file(|_| true);
            mock_which(|_| None);
            assert!(match_(&cmd(script, output)), "{script}");
        }
    }

    #[test]
    fn test_not_match() {
        for (script, output, gradlew, which) in [
            ("gradle tasks", "gradle: not found", false, None),
            ("gradle tasks", "command not found", true, Some("/usr/bin/gradle")),
            ("npm tasks", "npm: not found", true, None),
        ] {
            mock_is_file(move |_| gradlew);
            mock_which(move |_| which.map(str::to_string));
            assert!(!match_(&cmd(script, output)), "{script}");
        }
    }

    #[test]
    fn test_get_new_command() {
        mock_is_file(|_| true);
        for (script, result) in [
            ("gradle assemble", "./gradlew assemble"),
            ("gradle --help", "./gradlew --help"),
            ("gradle build -c", "./gradlew build -c"),
        ] {
            assert_eq!(get_new_command(&cmd(script, "")), result, "{script}");
        }
    }
}
