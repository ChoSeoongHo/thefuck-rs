//! Port of `thefuck/rules/sudo_command_from_user_path.py`.

use crate::prelude::*;

fn get_command_name(command: &Command) -> Option<String> {
    pyre::findall(r"sudo: (.*): command not found", command.output()).into_iter().next()
}

fn match_(command: &Command) -> bool {
    for_app(command, &["sudo"], |command| {
        if command.output().contains("command not found") {
            let command_name = get_command_name(command)
                .unwrap_or_else(|| panic!("TypeError: expected str, bytes or os.PathLike object, not NoneType"));
            return which(&command_name).is_some();
        }
        false
    })
}

fn get_new_command(command: &Command) -> NewCommand {
    let command_name = get_command_name(command)
        .unwrap_or_else(|| panic!("TypeError: first argument must be string or compiled pattern"));
    replace_argument(&command.script, &command_name, &format!("env \"PATH=$PATH\" {command_name}")).into()
}

pub const RULE: RuleDef = RuleDef::new("sudo_command_from_user_path", match_, get_new_command);

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::*;

    fn output(name: &str) -> String {
        format!("sudo: {name}: command not found")
    }

    #[test]
    fn test_match() {
        for (script, out) in
            [("sudo npm install -g react-native-cli", output("npm")), ("sudo -u app appcfg update .", output("appcfg"))]
        {
            mock_which(|_| Some("/usr/bin/app".to_string()));
            assert!(match_(&cmd(script, &out)), "{script}");
        }
    }

    #[test]
    fn test_not_match() {
        for (script, out, which_result) in [
            ("npm --version", output("npm"), Some("/usr/bin/npm")),
            ("sudo npm --version", String::new(), Some("/usr/bin/npm")),
            ("sudo npm --version", output("npm"), None),
        ] {
            mock_which(move |_| which_result.map(str::to_string));
            assert!(!match_(&cmd(script, &out)), "{script}");
        }
    }

    #[test]
    fn test_get_new_command() {
        for (script, out, result) in [
            (
                "sudo npm install -g react-native-cli",
                output("npm"),
                "sudo env \"PATH=$PATH\" npm install -g react-native-cli",
            ),
            ("sudo -u app appcfg update .", output("appcfg"), "sudo -u app env \"PATH=$PATH\" appcfg update ."),
        ] {
            assert_eq!(get_new_command(&cmd(script, &out)), result, "{script}");
        }
    }
}
