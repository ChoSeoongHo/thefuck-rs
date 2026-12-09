use crate::argument_parser::Arguments;
use crate::conf::{self, settings};
use crate::consts::DIFF_WITH_ALIAS;
use crate::corrector::get_corrected_commands;
use crate::difflib::SequenceMatcher;
use crate::logs;
use crate::os;
use crate::types::Command;
use crate::ui::select_command;
use crate::utils::{get_alias, get_all_executables};

pub fn get_raw_command(known_args: &Arguments) -> Vec<String> {
    if let Some(force_command) = known_args.force_command.as_ref().filter(|c| !c.is_empty()) {
        return vec![force_command.clone()];
    }
    let history = os::environ_get("TF_HISTORY").unwrap_or_default();
    if history.is_empty() {
        return known_args.command.clone();
    }
    let alias = get_alias();
    let executables = get_all_executables();
    for command in history.split('\n').rev() {
        let diff = SequenceMatcher::new(&alias, command).ratio();
        if diff < DIFF_WITH_ALIAS || executables.iter().any(|e| e == command) {
            return vec![command.to_string()];
        }
    }
    Vec::new()
}

/// Fixes the previous command; returns the exit status.
pub fn fix_command(known_args: &Arguments) -> i32 {
    conf::init(Some(known_args));
    let _timer = logs::debug_time("Total");
    let pformatted = settings().borrow().pformat();
    logs::debug(&format!("Run with settings: {pformatted}"));
    let raw_command = get_raw_command(known_args);
    let Some(command) = Command::from_raw_script(&raw_command) else {
        logs::debug("Empty command, nothing to do");
        return 0;
    };
    let corrected_commands = get_corrected_commands(&command);
    match select_command(corrected_commands) {
        Some(selected_command) => {
            selected_command.run(&command);
            0
        }
        None => 1,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::*;

    #[test]
    fn test_from_force_command_argument() {
        let args = Arguments { force_command: Some("git brunch".into()), ..Default::default() };
        assert_eq!(get_raw_command(&args), vec!["git brunch"]);
    }

    #[test]
    fn test_from_command_argument() {
        let args = Arguments { command: vec!["sl".into()], ..Default::default() };
        assert_eq!(get_raw_command(&args), vec!["sl"]);
    }

    #[test]
    fn test_from_history() {
        crate::utils::set_memoize_disabled(true);
        for (history, result) in [
            ("git br", "git br"),
            ("git br\nfcuk", "git br"),
            ("git br\nfcuk\nls", "ls"),
            ("git br\nfcuk\nls\nfuk", "ls"),
        ] {
            set_env("TF_HISTORY", history);
            assert_eq!(get_raw_command(&Arguments::default()), vec![result]);
        }
    }

    #[test]
    fn history_of_aliases_only_yields_nothing() {
        crate::utils::set_memoize_disabled(true);
        set_env("PATH", "");
        set_env("TF_HISTORY", "fuck\nfuk");
        crate::os::with_hooks(|h| h.listdir = Some(std::rc::Rc::new(|_: &str| Ok(vec![]))));
        assert!(get_raw_command(&Arguments::default()).is_empty());
    }
}
