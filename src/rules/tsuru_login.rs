//! Port of `thefuck/rules/tsuru_login.py`.

use crate::prelude::*;

fn match_(command: &Command) -> bool {
    for_app(command, &["tsuru"], |command| {
        command.output().contains("not authenticated") && command.output().contains("session has expired")
    })
}

fn get_new_command(command: &Command) -> NewCommand {
    shell().and_(&["tsuru login", &command.script]).into()
}

pub const RULE: RuleDef = RuleDef::new("tsuru_login", match_, get_new_command);

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::*;

    const ERROR_MSG: [&str; 2] = [
        "Error: you're not authenticated or your session has expired.",
        "You're not authenticated or your session has expired. Please use \"login\" command for authentication.",
    ];

    #[test]
    fn test_match() {
        assert!(match_(&cmd("tsuru app-shell", ERROR_MSG[0])));
        assert!(match_(&cmd("tsuru app-log -f", ERROR_MSG[1])));
    }

    #[test]
    fn test_not_match() {
        for (script, output) in [
            ("tsuru", ""),
            ("tsuru app-restart", "Error: unauthorized"),
            ("tsuru app-log -f", "Error: unparseable data"),
        ] {
            assert!(!match_(&cmd(script, output)), "{script}");
        }
    }

    #[test]
    fn test_get_new_command() {
        assert_eq!(get_new_command(&cmd("tsuru app-shell", ERROR_MSG[0])), "tsuru login && tsuru app-shell");
        assert_eq!(get_new_command(&cmd("tsuru app-log -f", ERROR_MSG[1])), "tsuru login && tsuru app-log -f");
    }
}
