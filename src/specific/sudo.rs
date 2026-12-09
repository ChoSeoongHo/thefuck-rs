use crate::types::{Command, NewCommand};

/// Result types that `@sudo_support` re-prefixes with `sudo`.
pub trait SudoResult {
    fn with_sudo(self) -> Self;
}

impl SudoResult for bool {
    fn with_sudo(self) -> Self {
        self
    }
}

impl SudoResult for NewCommand {
    fn with_sudo(self) -> Self {
        match self {
            NewCommand::One(s) if s.is_empty() => NewCommand::One(s),
            NewCommand::One(s) => NewCommand::One(format!("sudo {s}")),
            NewCommand::Many(v) => NewCommand::Many(v.into_iter().map(|x| format!("sudo {x}")).collect()),
            NewCommand::PyNone => NewCommand::PyNone,
        }
    }
}

/// `@sudo_support`: removes `sudo ` before calling `f` and adds it to the result.
pub fn sudo_support<R: SudoResult>(command: &Command, f: impl FnOnce(&Command) -> R) -> R {
    match command.script.strip_prefix("sudo ") {
        Some(rest) => f(&command.update_script(rest)).with_sudo(),
        None => f(command),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn check<R: SudoResult + PartialEq + std::fmt::Debug>(return_value: R, script: &str, called: &str, result: R) {
        let called = called.to_string();
        let got = sudo_support(&Command::new(script, ""), move |c| {
            assert_eq!(*c, Command::new(called.as_str(), ""));
            return_value
        });
        assert_eq!(got, result);
    }

    #[test]
    fn test_sudo_support() {
        check(NewCommand::from("ls -lah"), "sudo ls", "ls", NewCommand::from("sudo ls -lah"));
        check(NewCommand::from("ls -lah"), "ls", "ls", NewCommand::from("ls -lah"));
        check(NewCommand::from(vec!["ls -lah"]), "sudo ls", "ls", NewCommand::from(vec!["sudo ls -lah"]));
        check(true, "sudo ls", "ls", true);
        check(true, "ls", "ls", true);
        check(false, "sudo ls", "ls", false);
        check(false, "ls", "ls", false);
        check(NewCommand::from(""), "sudo ls", "ls", NewCommand::from(""));
    }
}
