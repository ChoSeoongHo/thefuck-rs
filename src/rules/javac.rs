//! Port of `thefuck/rules/javac.py`.

use crate::prelude::*;

fn match_(command: &Command) -> bool {
    for_app(command, &["javac"], |command| !command.script.ends_with(".java"))
}

fn get_new_command(command: &Command) -> NewCommand {
    format!("{}.java", command.script).into()
}

pub const RULE: RuleDef = RuleDef::new("javac", match_, get_new_command);

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::*;

    #[test]
    fn test_match() {
        for script in ["javac foo", "javac bar"] {
            assert!(match_(&cmd(script, "")), "{script}");
        }
    }

    #[test]
    fn test_get_new_command() {
        for (script, new_command) in [("javac foo", "javac foo.java"), ("javac bar", "javac bar.java")] {
            assert_eq!(get_new_command(&cmd(script, "")), new_command, "{script}");
        }
    }
}
