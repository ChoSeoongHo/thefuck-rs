//! Port of `thefuck/rules/nixos_cmd_not_found.py`.

use crate::prelude::*;
use crate::specific::nix_available;

const REGEX: &str = r"nix-env -iA ([^\s]*)";

fn match_(command: &Command) -> bool {
    !pyre::findall(REGEX, command.output()).is_empty()
}

fn get_new_command(command: &Command) -> NewCommand {
    let found = pyre::findall(REGEX, command.output());
    let name = pystr::at(&found, 0);
    shell().and_(&[&format!("nix-env -iA {name}"), &command.script]).into()
}

pub const RULE: RuleDef =
    RuleDef { enabled_by_default: nix_available, ..RuleDef::new("nixos_cmd_not_found", match_, get_new_command) };

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::*;

    #[test]
    fn test_match() {
        assert!(match_(&cmd("vim", "nix-env -iA nixos.vim")));
    }

    #[test]
    fn test_not_match() {
        for command in [cmd("vim", ""), cmd("", "")] {
            assert!(!match_(&command), "{}", command.script);
        }
    }

    #[test]
    fn test_get_new_command() {
        for (command, new_command) in [
            (cmd("vim", "nix-env -iA nixos.vim"), "nix-env -iA nixos.vim && vim"),
            (cmd("pacman", "nix-env -iA nixos.pacman"), "nix-env -iA nixos.pacman && pacman"),
        ] {
            assert_eq!(get_new_command(&command), new_command, "{}", command.script);
        }
    }

    #[test]
    fn enabled_only_with_nix() {
        mock_which(|name| (name == "nix").then(|| "/usr/bin/nix".to_string()));
        assert!((RULE.enabled_by_default)());
        mock_which(|_| None);
        assert!(!(RULE.enabled_by_default)());
    }
}
