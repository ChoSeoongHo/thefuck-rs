//! Port of `thefuck/rules/pacman.py`.

use crate::prelude::*;
use crate::specific::archlinux::{archlinux_env, get_pkgfile};

#[cfg(test)]
thread_local! {
    static PACMAN_OVERRIDE: std::cell::RefCell<Option<String>> = const { std::cell::RefCell::new(None) };
}

/// The module-level `pacman` of the original (`None` when no pacman variant is installed).
fn pacman_cmd() -> String {
    #[cfg(test)]
    if let Some(over) = PACMAN_OVERRIDE.with(|o| o.borrow().clone()) {
        return over;
    }
    archlinux_env().1.map_or_else(|| "None".to_string(), str::to_string)
}

fn enabled_by_default() -> bool {
    archlinux_env().0
}

fn match_(command: &Command) -> bool {
    command.output().contains("not found") && !get_pkgfile(&command.script).is_empty()
}

fn get_new_command(command: &Command) -> NewCommand {
    let packages = get_pkgfile(&command.script);
    let pacman = pacman_cmd();
    packages
        .iter()
        .map(|package| shell().and_(&[&format!("{pacman} -S {package}"), &command.script]))
        .collect::<Vec<_>>()
        .into()
}

pub const RULE: RuleDef = RuleDef { enabled_by_default, ..RuleDef::new("pacman", match_, get_new_command) };

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::*;

    const PKGFILE_OUTPUT_SUDO: &str = "core/sudo 1.8.13-13/usr/bin/sudo";
    const PKGFILE_OUTPUT_CONVERT: &str = "extra/imagemagick 6.9.1.0-1\t/usr/bin/convert";
    const PKGFILE_OUTPUT_VIM: &str = "extra/gvim 7.4.712-1        \t/usr/bin/vim
extra/gvim-python3 7.4.712-1\t/usr/bin/vim
extra/vim 7.4.712-1         \t/usr/bin/vim
extra/vim-minimal 7.4.712-1 \t/usr/bin/vim
extra/vim-python3 7.4.712-1 \t/usr/bin/vim";

    fn pacman_available() -> bool {
        enabled_by_default()
    }

    fn mock_pacman_env() {
        PACMAN_OVERRIDE.with(|o| *o.borrow_mut() = Some("pacman".to_string()));
    }

    fn vim_possibilities(prefix: &str) -> Vec<String> {
        ["gvim", "gvim-python3", "vim", "vim-minimal", "vim-python3"]
            .iter()
            .map(|p| format!("pacman -S extra/{p} && {prefix}vim"))
            .collect()
    }

    #[test]
    fn test_match() {
        if !pacman_available() {
            return;
        }
        for command in [cmd("vim", "vim: command not found"), cmd("sudo vim", "sudo: vim: command not found")] {
            assert!(match_(&command), "{}", command.script);
        }
    }

    #[test]
    fn test_match_mocked() {
        mock_pacman_env();
        for command in [cmd("vim", "vim: command not found"), cmd("sudo vim", "sudo: vim: command not found")] {
            mock_run_stdout(PKGFILE_OUTPUT_VIM);
            assert!(match_(&command), "{}", command.script);
        }
    }

    #[test]
    fn test_not_match() {
        for command in [cmd("vim", ""), cmd("", ""), cmd("sudo vim", ""), cmd("", "")] {
            assert!(!match_(&command), "{}", command.script);
        }
    }

    #[test]
    fn test_get_new_command() {
        if !pacman_available() {
            return;
        }
        let pacman = pacman_cmd();
        for (command, new_command) in [
            (
                cmd("vim", ""),
                vim_possibilities("").iter().map(|s| s.replacen("pacman", &pacman, 1)).collect::<Vec<_>>(),
            ),
            (
                cmd("sudo vim", ""),
                vim_possibilities("sudo ").iter().map(|s| s.replacen("pacman", &pacman, 1)).collect(),
            ),
            (cmd("convert", ""), vec![format!("{pacman} -S extra/imagemagick && convert")]),
            (cmd("sudo convert", ""), vec![format!("{pacman} -S extra/imagemagick && sudo convert")]),
        ] {
            assert_eq!(get_new_command(&command), NewCommand::from(new_command), "{}", command.script);
        }
    }

    #[test]
    fn test_get_new_command_mocked() {
        mock_pacman_env();
        for (command, new_command, return_value) in [
            (cmd("vim", ""), vim_possibilities(""), PKGFILE_OUTPUT_VIM),
            (cmd("sudo vim", ""), vim_possibilities("sudo "), PKGFILE_OUTPUT_VIM),
            (cmd("convert", ""), vec!["pacman -S extra/imagemagick && convert".to_string()], PKGFILE_OUTPUT_CONVERT),
            (cmd("sudo", ""), vec!["pacman -S core/sudo && sudo".to_string()], PKGFILE_OUTPUT_SUDO),
            (
                cmd("sudo convert", ""),
                vec!["pacman -S extra/imagemagick && sudo convert".to_string()],
                PKGFILE_OUTPUT_CONVERT,
            ),
        ] {
            mock_run_stdout(return_value);
            assert_eq!(get_new_command(&command), NewCommand::from(new_command), "{}", command.script);
        }
    }

    #[test]
    fn enabled_follows_pkgfile() {
        mock_which(|name| matches!(name, "pacman" | "pkgfile").then(|| format!("/usr/bin/{name}")));
        assert!((RULE.enabled_by_default)());
        mock_which(|name| (name == "pacman").then(|| "/usr/bin/pacman".to_string()));
        assert!(!(RULE.enabled_by_default)());
    }
}
