//! Port of `thefuck/rules/apt_get.py`.
//!
//! The original imports Ubuntu's Python module `CommandNotFound`, which cannot exist
//! for a native binary, so this is the `except ImportError` branch: the rule is
//! disabled by default and `_get_packages` is never defined. A forced-enabled rule
//! therefore hits `NameError` as soon as it needs a package lookup.

use crate::prelude::*;

fn enabled_by_default() -> bool {
    false
}

fn get_executable(command: &Command) -> String {
    let parts = command.script_parts();
    if pystr::at(parts, 0) == "sudo" { pystr::at(parts, 1).clone() } else { pystr::at(parts, 0).clone() }
}

fn get_package(_executable: &str) -> Option<String> {
    panic!("NameError: name '_get_packages' is not defined")
}

fn match_(command: &Command) -> bool {
    if command.output().contains("not found") || command.output().contains("not installed") {
        let executable = get_executable(command);
        which(&executable).is_none() && get_package(&executable).is_some_and(|package| !package.is_empty())
    } else {
        false
    }
}

fn get_new_command(command: &Command) -> NewCommand {
    let executable = get_executable(command);
    let name = get_package(&executable);
    let formatme = shell().and_(&["sudo apt-get install {}", "{}"]);
    formatme.replacen("{}", name.as_deref().unwrap_or("None"), 1).replacen("{}", &command.script, 1).into()
}

pub const RULE: RuleDef = RuleDef { enabled_by_default, ..RuleDef::new("apt_get", match_, get_new_command) };

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::*;

    // Original tests that cannot apply: `test_match` (3 cases), the `test_not_match`
    // cases that rely on a patched `_get_packages` returning `[]`, and
    // `test_get_new_command` (4 cases). They all patch `thefuck.rules.apt_get._get_packages`
    // with `create=True`, an attribute that does not exist when `CommandNotFound`
    // cannot be imported; here that lookup is a `NameError` (covered below).

    #[test]
    fn disabled_by_default() {
        assert!(!(RULE.enabled_by_default)());
        mock_which(|_| Some("/usr/bin/apt-get".to_string()));
        assert!(!(RULE.enabled_by_default)());
    }

    #[test]
    fn test_not_match() {
        for (script, output, which) in [
            ("vim", "", None),
            ("", "", None),
            ("vim", "vim: command not found", Some("/usr/bin/vim")),
            ("sudo vim", "vim: command not found", Some("/usr/bin/vim")),
        ] {
            mock_which(move |_| which.map(str::to_string));
            assert!(!match_(&cmd(script, output)), "{script}");
        }
    }

    #[test]
    #[should_panic(expected = "NameError: name '_get_packages' is not defined")]
    fn match_without_command_not_found_module_raises() {
        mock_which(|_| None);
        match_(&cmd("a_bad_cmd", "a_bad_cmd: command not found"));
    }

    #[test]
    fn forced_rule_does_not_match_on_name_error() {
        mock_which(|_| None);
        let mut rule = rule("apt_get");
        rule.match_ = std::rc::Rc::new(match_);
        assert!(!rule.is_match(&cmd("vim", "vim: command not found")));
    }

    #[test]
    #[should_panic(expected = "NameError: name '_get_packages' is not defined")]
    fn get_new_command_raises_name_error() {
        get_new_command(&cmd("sudo vim", ""));
    }

    #[test]
    #[should_panic(expected = "IndexError")]
    fn get_new_command_without_executable_raises_index_error() {
        get_new_command(&cmd("", ""));
    }
}
