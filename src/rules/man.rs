//! Port of `thefuck/rules/man.py`.

use crate::prelude::*;

fn match_(command: &Command) -> bool {
    for_app_at_least(command, &["man"], 1, |_| true)
}

fn get_new_command(command: &Command) -> NewCommand {
    if command.script.contains('3') {
        return command.script.replace('3', "2").into();
    }
    if command.script.contains('2') {
        return command.script.replace('2', "3").into();
    }

    let last_arg = pystr::at(command.script_parts(), -1);
    let help_command = format!("{last_arg} --help");

    // If there are no man pages for last_arg, suggest `last_arg --help` instead.
    // Otherwise, suggest `--help` after suggesting other man page sections.
    if pystr::strip(command.output()) == format!("No manual entry for {last_arg}") {
        return vec![help_command].into();
    }

    let mut split_cmd2 = command.script_parts().to_vec();
    let mut split_cmd3 = split_cmd2.clone();

    split_cmd2.insert(1, " 2 ".to_string());
    split_cmd3.insert(1, " 3 ".to_string());

    vec![split_cmd3.concat(), split_cmd2.concat(), help_command].into()
}

pub const RULE: RuleDef = RuleDef::new("man", match_, get_new_command);

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::*;

    #[test]
    fn test_match() {
        for script in
            ["man read", "man 2 read", "man 3 read", "man -s2 read", "man -s3 read", "man -s 2 read", "man -s 3 read"]
        {
            assert!(match_(&cmd(script, "")), "{script}");
        }
    }

    #[test]
    fn test_not_match() {
        for script in ["man", "man "] {
            assert!(!match_(&cmd(script, "")), "{script}");
        }
    }

    #[test]
    fn test_get_new_command() {
        let many = |v: &[&str]| NewCommand::from(v.to_vec());
        for (command, new_command) in [
            (cmd("man read", ""), many(&["man 3 read", "man 2 read", "read --help"])),
            (cmd("man missing", "No manual entry for missing\n"), many(&["missing --help"])),
            (cmd("man 2 read", ""), "man 3 read".into()),
            (cmd("man 3 read", ""), "man 2 read".into()),
            (cmd("man -s2 read", ""), "man -s3 read".into()),
            (cmd("man -s3 read", ""), "man -s2 read".into()),
            (cmd("man -s 2 read", ""), "man -s 3 read".into()),
            (cmd("man -s 3 read", ""), "man -s 2 read".into()),
        ] {
            assert_eq!(get_new_command(&command), new_command, "{}", command.script);
        }
    }
}
