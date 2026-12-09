//! Port of `thefuck/rules/brew_uninstall.py`.

use crate::prelude::*;

fn match_(command: &Command) -> bool {
    for_app_at_least(command, &["brew"], 2, |command| {
        ["uninstall", "rm", "remove"].contains(&pystr::at(command.script_parts(), 1).as_str())
            && command.output().contains("brew uninstall --force")
    })
}

fn get_new_command(command: &Command) -> NewCommand {
    let mut command_parts = command.script_parts().to_vec();
    if command_parts.len() < 2 {
        panic!("IndexError: list assignment index out of range");
    }
    command_parts[1] = "uninstall".to_string();
    command_parts.insert(2.min(command_parts.len()), "--force".to_string());
    command_parts.join(" ").into()
}

pub const RULE: RuleDef = RuleDef::new("brew_uninstall", match_, get_new_command);

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::*;

    const OUTPUT: &str = "Uninstalling /usr/local/Cellar/tbb/4.4-20160916... (118 files, 1.9M)\n\
tbb 4.4-20160526, 4.4-20160722 are still installed.\n\
Remove all versions with `brew uninstall --force tbb`.\n";

    #[test]
    fn test_match() {
        for script in ["brew uninstall tbb", "brew rm tbb", "brew remove tbb"] {
            assert!(match_(&cmd(script, OUTPUT)), "{script}");
        }
    }

    #[test]
    fn test_not_match() {
        let output = "Uninstalling /usr/local/Cellar/gnuplot/5.0.4_1... (44 files, 2.3M)\n";
        assert!(!match_(&cmd("brew remove gnuplot", output)));
    }

    #[test]
    fn test_get_new_command() {
        assert_eq!(get_new_command(&cmd("brew uninstall tbb", OUTPUT)), "brew uninstall --force tbb");
    }

    #[test]
    fn aliases_are_replaced() {
        assert_eq!(get_new_command(&cmd("brew rm tbb", OUTPUT)), "brew uninstall --force tbb");
    }
}
