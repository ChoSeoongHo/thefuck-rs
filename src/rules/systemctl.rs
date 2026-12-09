//! Port of `thefuck/rules/systemctl.py`.

use crate::prelude::*;

fn match_(command: &Command) -> bool {
    sudo_support(command, |command| {
        for_app(command, &["systemctl"], |command| {
            // Catches "Unknown operation 'service'." when executing systemctl
            // with misordered arguments.
            let cmd = command.script_parts();
            if cmd.is_empty() || !command.output().contains("Unknown operation '") {
                return false;
            }
            let index = cmd
                .iter()
                .position(|p| p == "systemctl")
                .unwrap_or_else(|| panic!("ValueError: 'systemctl' is not in list"));
            cmd.len() - index == 3
        })
    })
}

fn get_new_command(command: &Command) -> NewCommand {
    sudo_support(command, |command| {
        let mut cmd = command.script_parts().to_vec();
        let n = cmd.len();
        if n < 2 {
            panic!("IndexError: list index out of range");
        }
        cmd.swap(n - 1, n - 2);
        cmd.join(" ").into()
    })
}

pub const RULE: RuleDef = RuleDef::new("systemctl", match_, get_new_command);

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::*;

    #[test]
    fn test_match() {
        assert!(match_(&cmd("systemctl nginx start", "Unknown operation 'nginx'.")));
        assert!(match_(&cmd("sudo systemctl nginx start", "Unknown operation 'nginx'.")));
        assert!(!match_(&cmd("systemctl start nginx", "")));
        assert!(!match_(&cmd("systemctl start nginx", "")));
        assert!(!match_(&cmd("sudo systemctl nginx", "Unknown operation 'nginx'.")));
        assert!(!match_(&cmd("systemctl nginx", "Unknown operation 'nginx'.")));
        assert!(!match_(&cmd(
            "systemctl start wtf",
            "Failed to start wtf.service: Unit wtf.service failed to load: No such file or directory."
        )));
    }

    #[test]
    fn test_get_new_command() {
        assert_eq!(get_new_command(&cmd("systemctl nginx start", "")), "systemctl start nginx");
        assert_eq!(get_new_command(&cmd("sudo systemctl nginx start", "")), "sudo systemctl start nginx");
    }
}
