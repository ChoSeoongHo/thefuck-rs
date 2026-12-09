//! Port of `thefuck/rules/pip_unknown_command.py`.

use crate::prelude::*;

fn match_(command: &Command) -> bool {
    sudo_support(command, |command| {
        for_app(command, &["pip", "pip2", "pip3"], |command| {
            command.script.contains("pip")
                && command.output().contains("unknown command")
                && command.output().contains("maybe you meant")
        })
    })
}

fn get_new_command(command: &Command) -> NewCommand {
    let broken = pyre::findall(r#"ERROR: unknown command "([^"]+)""#, command.output());
    let broken_cmd = pystr::at(&broken, 0);
    let new = pyre::findall(r#"maybe you meant "([^"]+)""#, command.output());
    let new_cmd = pystr::at(&new, 0);

    replace_argument(&command.script, broken_cmd, new_cmd).into()
}

pub const RULE: RuleDef = RuleDef::new("pip_unknown_command", match_, get_new_command);

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::*;

    fn pip_unknown_cmd(broken: &str, suggested: &str) -> String {
        format!("ERROR: unknown command \"{broken}\" - maybe you meant \"{suggested}\"")
    }

    #[test]
    fn test_match() {
        assert!(match_(&cmd("pip instatl", &pip_unknown_cmd("instatl", "install"))));
        assert!(!match_(&cmd("pip i", "ERROR: unknown command \"i\"")));
    }

    #[test]
    fn test_get_new_command() {
        for (script, broken, suggested, new_cmd) in [
            ("pip un+install thefuck", "un+install", "uninstall", "pip uninstall thefuck"),
            ("pip instatl", "instatl", "install", "pip install"),
        ] {
            assert_eq!(get_new_command(&cmd(script, &pip_unknown_cmd(broken, suggested))), new_cmd, "{script}");
        }
    }
}
