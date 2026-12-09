//! Port of `thefuck/rules/go_run.py`.

use crate::prelude::*;

// Appends .go when compiling go files
//
// Example:
// > go run foo
// error: go run: no go files listed

fn match_(command: &Command) -> bool {
    for_app(command, &["go"], |command| command.script.starts_with("go run ") && !command.script.ends_with(".go"))
}

fn get_new_command(command: &Command) -> NewCommand {
    format!("{}.go", command.script).into()
}

pub const RULE: RuleDef = RuleDef::new("go_run", match_, get_new_command);

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::*;

    #[test]
    fn test_match() {
        for script in ["go run foo", "go run bar"] {
            assert!(match_(&cmd(script, "")), "{script}");
        }
    }

    #[test]
    fn test_get_new_command() {
        for (script, new_command) in [("go run foo", "go run foo.go"), ("go run bar", "go run bar.go")] {
            assert_eq!(get_new_command(&cmd(script, "")), new_command, "{script}");
        }
    }
}
