//! Port of `thefuck/rules/chmod_x.py`.

use crate::prelude::*;

fn match_(command: &Command) -> bool {
    command.script.starts_with("./")
        && command.output().to_lowercase().contains("permission denied")
        && os::exists(pystr::at(command.script_parts(), 0))
        && !os::access_x(pystr::at(command.script_parts(), 0))
}

fn get_new_command(command: &Command) -> NewCommand {
    let chmod = format!("chmod +x {}", pystr::slice(pystr::at(command.script_parts(), 0), Some(2), None));
    shell().and_(&[&chmod, &command.script]).into()
}

pub const RULE: RuleDef = RuleDef::new("chmod_x", match_, get_new_command);

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::*;

    #[test]
    fn test_match() {
        mock_exists(|_| true);
        mock_access_x(|_| false);
        for (script, output) in [
            ("./gradlew build", "gradlew: Permission denied"),
            ("./install.sh --help", "install.sh: permission denied"),
        ] {
            assert!(match_(&cmd(script, output)), "{script}");
        }
    }

    #[test]
    fn test_not_match() {
        for (script, output, exists, callable) in [
            ("./gradlew build", "gradlew: Permission denied", true, true),
            ("./gradlew build", "gradlew: Permission denied", false, false),
            ("./gradlew build", "gradlew: error", true, false),
            ("gradlew build", "gradlew: Permission denied", true, false),
        ] {
            mock_exists(move |_| exists);
            mock_access_x(move |_| callable);
            assert!(!match_(&cmd(script, output)), "{script}");
        }
    }

    #[test]
    fn test_get_new_command() {
        for (script, result) in [
            ("./gradlew build", "chmod +x gradlew && ./gradlew build"),
            ("./install.sh --help", "chmod +x install.sh && ./install.sh --help"),
        ] {
            assert_eq!(get_new_command(&cmd(script, "")), result, "{script}");
        }
    }
}
