//! Port of `thefuck/rules/wrong_hyphen_before_subcommand.py`.

use crate::prelude::*;

fn match_(command: &Command) -> bool {
    sudo_support(command, |command| {
        let first_part = pystr::at(command.script_parts(), 0);
        if !first_part.contains('-') || get_all_executables().iter().any(|e| e == first_part) {
            return false;
        }
        let cmd = pystr::split_n(first_part, "-", 1)[0];
        get_all_executables().iter().any(|e| e == cmd)
    })
}

fn get_new_command(command: &Command) -> NewCommand {
    sudo_support(command, |command| command.script.replacen('-', " ", 1).into())
}

pub const RULE: RuleDef = RuleDef {
    priority: 4500,
    requires_output: false,
    ..RuleDef::new("wrong_hyphen_before_subcommand", match_, get_new_command)
};

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::*;

    fn setup() {
        mock_executables(&["git", "apt", "apt-get", "ls", "pwd"]);
    }

    #[test]
    fn test_match() {
        setup();
        for script in ["git-log", "apt-install python"] {
            assert!(match_(&cmd(script, "")), "{script}");
        }
    }

    #[test]
    fn test_not_match() {
        setup();
        for script in ["ls -la", "git2-make", "apt-get install python"] {
            assert!(!match_(&cmd(script, "")), "{script}");
        }
    }

    #[test]
    fn test_get_new_command() {
        for (script, new_command) in [("git-log", "git log"), ("apt-install python", "apt install python")] {
            assert_eq!(get_new_command(&cmd(script, "")), new_command, "{script}");
        }
    }

    #[test]
    fn attributes() {
        assert_eq!(RULE.priority, 4500);
        assert!(!std::hint::black_box(RULE).requires_output);
    }
}
