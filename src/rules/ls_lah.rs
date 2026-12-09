//! Port of `thefuck/rules/ls_lah.py`.

use crate::prelude::*;

fn match_(command: &Command) -> bool {
    for_app(command, &["ls"], |command| !command.script_parts().is_empty() && !command.script.contains("ls -"))
}

fn get_new_command(command: &Command) -> NewCommand {
    let mut parts = command.script_parts().to_vec();
    if parts.is_empty() {
        panic!("IndexError: list assignment index out of range");
    }
    parts[0] = "ls -lah".to_string();
    parts.join(" ").into()
}

pub const RULE: RuleDef = RuleDef::new("ls_lah", match_, get_new_command);

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::*;

    #[test]
    fn test_match() {
        assert!(match_(&cmd("ls", "")));
        assert!(match_(&cmd("ls file.py", "")));
        assert!(match_(&cmd("ls /opt", "")));
        assert!(!match_(&cmd("ls -lah /opt", "")));
        assert!(!match_(&cmd("pacman -S binutils", "")));
        assert!(!match_(&cmd("lsof", "")));
    }

    #[test]
    fn test_get_new_command() {
        assert_eq!(get_new_command(&cmd("ls file.py", "")), "ls -lah file.py");
        assert_eq!(get_new_command(&cmd("ls", "")), "ls -lah");
    }
}
