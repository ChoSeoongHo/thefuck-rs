//! Port of `thefuck/rules/ln_s_order.py`.

use crate::prelude::*;

/// When arguments order is wrong first argument will be destination.
fn get_destination(script_parts: &[String]) -> Option<String> {
    script_parts.iter().find(|part| !matches!(part.as_str(), "ln" | "-s" | "--symbolic") && os::exists(part)).cloned()
}

fn match_(command: &Command) -> bool {
    sudo_support(command, |command| {
        let parts = command.script_parts();
        pystr::at(parts, 0) == "ln"
            && parts.iter().any(|p| p == "-s" || p == "--symbolic")
            && command.output().contains("File exists")
            && get_destination(parts).is_some()
    })
}

fn get_new_command(command: &Command) -> NewCommand {
    sudo_support(command, |command| {
        let destination = get_destination(command.script_parts());
        let mut parts = command.script_parts().to_vec();
        let destination = destination.unwrap_or_else(|| panic!("ValueError: list.remove(x): x not in list"));
        let index = parts
            .iter()
            .position(|p| *p == destination)
            .unwrap_or_else(|| panic!("ValueError: list.remove(x): x not in list"));
        parts.remove(index);
        parts.push(destination);
        parts.join(" ").into()
    })
}

pub const RULE: RuleDef = RuleDef::new("ln_s_order", match_, get_new_command);

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::*;

    fn get_output(destination: &str) -> String {
        format!("ln: failed to create symbolic link '{destination}': File exists")
    }

    #[test]
    fn test_not_match() {
        for (script, output, exists) in [
            ("ln dest source", get_output("source"), true),
            ("ls -s dest source", get_output("source"), true),
            ("ln -s dest source", String::new(), true),
            ("ln -s dest source", get_output("source"), false),
        ] {
            mock_exists(move |_| exists);
            assert!(!match_(&cmd(script, &output)), "{script}");
        }
    }

    #[test]
    fn test_match() {
        mock_exists(|_| true);
        for (script, result) in [
            ("ln -s dest source", "ln -s source dest"),
            ("ln dest -s source", "ln -s source dest"),
            ("ln dest source -s", "ln source -s dest"),
        ] {
            let output = get_output("source");
            assert!(match_(&cmd(script, &output)), "{script}");
            assert_eq!(get_new_command(&cmd(script, &output)), result, "{script}");
        }
    }
}
