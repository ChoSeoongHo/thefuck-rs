//! Port of `thefuck/rules/brew_link.py`.

use crate::prelude::*;

fn match_(command: &Command) -> bool {
    for_app_at_least(command, &["brew"], 2, |command| {
        ["ln", "link"].contains(&pystr::at(command.script_parts(), 1).as_str())
            && command.output().contains("brew link --overwrite --dry-run")
    })
}

fn get_new_command(command: &Command) -> NewCommand {
    let mut command_parts = command.script_parts().to_vec();
    if command_parts.len() < 2 {
        panic!("IndexError: list assignment index out of range");
    }
    command_parts[1] = "link".to_string();
    command_parts.insert(2.min(command_parts.len()), "--overwrite".to_string());
    command_parts.insert(3.min(command_parts.len()), "--dry-run".to_string());
    command_parts.join(" ").into()
}

pub const RULE: RuleDef = RuleDef::new("brew_link", match_, get_new_command);

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::*;

    const OUTPUT: &str = "Error: Could not symlink bin/gcp\n\
Target /usr/local/bin/gcp\n\
already exists. You may want to remove it:\n\
\x20 rm '/usr/local/bin/gcp'\n\
\n\
To force the link and overwrite all conflicting files:\n\
\x20 brew link --overwrite coreutils\n\
\n\
To list all files that would be deleted:\n\
\x20 brew link --overwrite --dry-run coreutils\n";

    #[test]
    fn test_match() {
        for script in ["brew link coreutils", "brew ln coreutils"] {
            assert!(match_(&cmd(script, OUTPUT)), "{script}");
        }
    }

    #[test]
    fn test_not_match() {
        assert!(!match_(&cmd("brew link coreutils", "")));
    }

    #[test]
    fn test_get_new_command() {
        assert_eq!(get_new_command(&cmd("brew link coreutils", OUTPUT)), "brew link --overwrite --dry-run coreutils");
    }

    #[test]
    fn ln_alias_is_replaced() {
        assert_eq!(get_new_command(&cmd("brew ln coreutils", OUTPUT)), "brew link --overwrite --dry-run coreutils");
    }
}
