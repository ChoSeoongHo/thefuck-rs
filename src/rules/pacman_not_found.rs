//! Port of `thefuck/rules/pacman_not_found.py`.
//!
//! Fixes wrong package names with pacman or yaourt.

use crate::prelude::*;
use crate::specific::archlinux::{archlinux_env, get_pkgfile};

fn enabled_by_default() -> bool {
    archlinux_env().0
}

fn match_(command: &Command) -> bool {
    let parts = command.script_parts();
    !parts.is_empty()
        && (matches!(parts[0].as_str(), "pacman" | "yay" | "pikaur" | "yaourt")
            || *pystr::sub(parts, Some(0), Some(2)) == ["sudo", "pacman"])
        && command.output().contains("error: target not found:")
}

fn get_new_command(command: &Command) -> NewCommand {
    let pgr = pystr::at(command.script_parts(), -1);
    replace_command(command, pgr, &get_pkgfile(pgr)).into()
}

pub const RULE: RuleDef = RuleDef { enabled_by_default, ..RuleDef::new("pacman_not_found", match_, get_new_command) };

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::*;

    const PKGFILE_OUTPUT_LLC: &str = "extra/llvm 3.6.0-5      /usr/bin/llc\nextra/llvm35 3.5.2-13/usr/bin/llc";
    const ERROR: &str = "error: target not found: llc";

    #[test]
    fn test_match() {
        for script in ["yay -S llc", "pikaur -S llc", "yaourt -S llc", "pacman llc", "sudo pacman llc"] {
            assert!(match_(&cmd(script, ERROR)), "{script}");
        }
    }

    #[test]
    fn test_match_mocked() {
        for script in ["yay -S llc", "pikaur -S llc", "yaourt -S llc", "pacman llc", "sudo pacman llc"] {
            mock_run_stdout(PKGFILE_OUTPUT_LLC);
            assert!(match_(&cmd(script, ERROR)), "{script}");
        }
    }

    fn fixed_cases() -> Vec<(&'static str, Vec<&'static str>)> {
        vec![
            ("yay -S llc", vec!["yay -S extra/llvm", "yay -S extra/llvm35"]),
            ("pikaur -S llc", vec!["pikaur -S extra/llvm", "pikaur -S extra/llvm35"]),
            ("yaourt -S llc", vec!["yaourt -S extra/llvm", "yaourt -S extra/llvm35"]),
            ("pacman -S llc", vec!["pacman -S extra/llvm", "pacman -S extra/llvm35"]),
            ("sudo pacman -S llc", vec!["sudo pacman -S extra/llvm", "sudo pacman -S extra/llvm35"]),
        ]
    }

    #[test]
    fn test_get_new_command() {
        if !enabled_by_default() {
            return;
        }
        for (script, fixed) in fixed_cases() {
            assert_eq!(get_new_command(&cmd(script, ERROR)), NewCommand::from(fixed), "{script}");
        }
    }

    #[test]
    fn test_get_new_command_mocked() {
        for (script, fixed) in fixed_cases() {
            mock_run_stdout(PKGFILE_OUTPUT_LLC);
            assert_eq!(get_new_command(&cmd(script, ERROR)), NewCommand::from(fixed), "{script}");
        }
    }
}
