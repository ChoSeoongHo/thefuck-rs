//! Port of `thefuck/rules/no_command.py`.

use crate::prelude::*;
use crate::utils::get_valid_history_without_current;

fn match_(command: &Command) -> bool {
    sudo_support(command, |command| {
        let first = pystr::at(command.script_parts(), 0);
        which(first).is_none()
            && (command.output().contains("not found") || command.output().contains("is not recognized as"))
            && !get_close_matches(first, &get_all_executables()).is_empty()
    })
}

fn get_used_executables(command: &Command) -> Vec<String> {
    get_valid_history_without_current(command)
        .iter()
        .map(|script| script.split(' ').next().unwrap_or("").to_string())
        .collect()
}

fn get_new_command(command: &Command) -> NewCommand {
    sudo_support(command, |command| {
        let old_command = pystr::at(command.script_parts(), 0);

        // One from history:
        let already_used = get_closest_opt(old_command, &get_used_executables(command), 0.6, false);
        let mut new_cmds: Vec<String> = match already_used {
            Some(used) if !used.is_empty() => vec![used],
            _ => Vec::new(),
        };

        // Other from all executables:
        let others: Vec<String> = get_close_matches(old_command, &get_all_executables())
            .into_iter()
            .filter(|c| !new_cmds.contains(c))
            .collect();
        new_cmds.extend(others);

        new_cmds.iter().map(|cmd| command.script.replacen(old_command, cmd, 1)).collect::<Vec<_>>().into()
    })
}

pub const RULE: RuleDef = RuleDef { priority: 3000, ..RuleDef::new("no_command", match_, get_new_command) };

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::*;

    fn setup(which_result: Option<&'static str>) {
        mock_executables(&["vim", "fsck", "git", "go", "python"]);
        mock_valid_history(&["git commit"]);
        mock_which(move |_| which_result.map(str::to_string));
        crate::utils::set_memoize_disabled(true);
    }

    #[test]
    fn test_match() {
        for (script, output) in [
            ("vom file.py", "vom: not found"),
            ("fucck", "fucck: not found"),
            ("puthon", "'puthon' is not recognized as an internal or external command"),
            ("got commit", "got: command not found"),
            ("gti commit -m \"new commit\"", "gti: command not found"),
        ] {
            setup(None);
            assert!(match_(&cmd(script, output)), "{script}");
        }
    }

    #[test]
    fn test_not_match() {
        for (script, output, which) in [
            ("qweqwe", "qweqwe: not found", None),
            ("vom file.py", "some text", None),
            ("vim file.py", "vim: not found", Some("vim")),
        ] {
            setup(which);
            assert!(!match_(&cmd(script, output)), "{script}");
        }
    }

    #[test]
    fn test_get_new_command() {
        for (script, result) in [
            ("vom file.py", vec!["vim file.py"]),
            ("fucck", vec!["fsck"]),
            ("got commit", vec!["git commit", "go commit"]),
            ("gti commit -m \"new commit\"", vec!["git commit -m \"new commit\""]),
        ] {
            setup(None);
            assert_eq!(get_new_command(&cmd(script, "")), NewCommand::from(result), "{script}");
        }
    }
}
