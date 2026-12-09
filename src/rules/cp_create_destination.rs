//! Port of `thefuck/rules/cp_create_destination.py`.

use crate::prelude::*;

fn match_(command: &Command) -> bool {
    for_app(command, &["cp", "mv"], |command| {
        let output = command.output();
        output.contains("No such file or directory")
            || (output.starts_with("cp: directory") && pystr::rstrip(output).ends_with("does not exist"))
    })
}

fn get_new_command(command: &Command) -> NewCommand {
    let mkdir = format!("mkdir -p {}", pystr::at(command.script_parts(), -1));
    shell().and_(&[&mkdir, &command.script]).into()
}

pub const RULE: RuleDef = RuleDef::new("cp_create_destination", match_, get_new_command);

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::*;

    #[test]
    fn test_match() {
        for (script, output) in [("cp", "cp: directory foo does not exist\n"), ("mv", "No such file or directory")] {
            assert!(match_(&cmd(script, output)), "{script}");
        }
    }

    #[test]
    fn test_not_match() {
        for (script, output) in [("cp", ""), ("mv", ""), ("ls", "No such file or directory")] {
            assert!(!match_(&cmd(script, output)), "{script}");
        }
    }

    #[test]
    fn test_get_new_command() {
        for (script, output, new_command) in [
            ("cp foo bar/", "cp: directory foo does not exist\n", "mkdir -p bar/ && cp foo bar/"),
            ("mv foo bar/", "No such file or directory", "mkdir -p bar/ && mv foo bar/"),
            ("cp foo bar/baz/", "cp: directory foo does not exist\n", "mkdir -p bar/baz/ && cp foo bar/baz/"),
        ] {
            assert_eq!(get_new_command(&cmd(script, output)), new_command, "{script}");
        }
    }
}
