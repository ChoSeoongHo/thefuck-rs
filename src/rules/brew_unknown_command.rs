//! Port of `thefuck/rules/brew_unknown_command.py`.

use crate::prelude::*;
use crate::specific::brew::{brew_available, get_brew_path_prefix};
use std::io;

const BREW_CMD_PATH: &str = "/Homebrew/Library/Homebrew/cmd";
const TAP_PATH: &str = "/Homebrew/Library/Taps";

fn get_brew_commands(brew_path_prefix: &str) -> io::Result<Vec<String>> {
    let brew_cmd_path = format!("{brew_path_prefix}{BREW_CMD_PATH}");

    Ok(os::listdir(&brew_cmd_path)?
        .into_iter()
        .filter(|name| name.ends_with(".rb") || name.ends_with(".sh"))
        .map(|name| name[..name.len() - 3].to_string())
        .collect())
}

fn get_brew_tap_specific_commands(brew_path_prefix: &str) -> io::Result<Vec<String>> {
    let mut commands = Vec::new();
    let brew_taps_path = format!("{brew_path_prefix}{TAP_PATH}");

    for user in get_directory_names_only(&brew_taps_path)? {
        let taps = get_directory_names_only(&format!("{brew_taps_path}/{user}"))?;

        // Brew Taps's naming rule
        for tap in taps.iter().filter(|tap| tap.starts_with("homebrew-")) {
            let tap_cmd_path = format!("{brew_taps_path}/{user}/{tap}/cmd");

            if os::is_dir(&tap_cmd_path) {
                for name in os::listdir(&tap_cmd_path)? {
                    if is_brew_tap_cmd_naming(&name) {
                        commands.push(name.replace("brew-", "").replace(".rb", ""));
                    }
                }
            }
        }
    }

    Ok(commands)
}

fn is_brew_tap_cmd_naming(name: &str) -> bool {
    name.starts_with("brew-") && name.ends_with(".rb")
}

fn get_directory_names_only(path: &str) -> io::Result<Vec<String>> {
    Ok(os::listdir(path)?.into_iter().filter(|d| os::is_dir(&crate::pypath::join(path, &[d]))).collect())
}

fn brew_commands() -> Vec<String> {
    if let Some(brew_path_prefix) = get_brew_path_prefix().filter(|prefix| !prefix.is_empty()) {
        let found = get_brew_commands(&brew_path_prefix).and_then(|mut commands| {
            commands.extend(get_brew_tap_specific_commands(&brew_path_prefix)?);
            Ok(commands)
        });
        if let Ok(commands) = found {
            return commands;
        }
    }

    // Failback commands for testing (Based on Homebrew 0.9.5)
    [
        "info",
        "home",
        "options",
        "install",
        "uninstall",
        "search",
        "list",
        "update",
        "upgrade",
        "pin",
        "unpin",
        "doctor",
        "create",
        "edit",
        "cask",
    ]
    .iter()
    .map(|s| s.to_string())
    .collect()
}

fn broken_command(command: &Command) -> String {
    pystr::at(&pyre::findall("Error: Unknown command: ([a-z]+)", command.output()), 0).clone()
}

fn match_(command: &Command) -> bool {
    let is_proper_command = command.script.contains("brew") && command.output().contains("Unknown command");

    if is_proper_command {
        let broken_cmd = broken_command(command);
        return !get_closest(&broken_cmd, &brew_commands()).is_empty();
    }
    false
}

fn get_new_command(command: &Command) -> NewCommand {
    let broken_cmd = broken_command(command);
    replace_command(command, &broken_cmd, &brew_commands()).into()
}

pub const RULE: RuleDef =
    RuleDef { enabled_by_default: brew_available, ..RuleDef::new("brew_unknown_command", match_, get_new_command) };

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::*;

    const BREW_UNKNOWN_CMD: &str = "Error: Unknown command: inst";
    const BREW_UNKNOWN_CMD2: &str = "Error: Unknown command: instaa";

    /// The original runs against whatever `brew --prefix` yields on the test machine;
    /// pin it to "brew is not installed" so the fallback command list is used.
    fn no_brew() {
        mock_run(|_| Err(io::Error::new(io::ErrorKind::NotFound, "[Errno 2] No such file or directory: 'brew'")));
    }

    #[test]
    fn test_match() {
        no_brew();
        assert!(match_(&cmd("brew inst", BREW_UNKNOWN_CMD)));
        for command in brew_commands() {
            assert!(!match_(&cmd(&format!("brew {command}"), "")), "{command}");
        }
    }

    #[test]
    fn test_get_new_command() {
        no_brew();
        assert_eq!(
            get_new_command(&cmd("brew inst", BREW_UNKNOWN_CMD)),
            vec!["brew list", "brew install", "brew uninstall"]
        );

        let cmds = get_new_command(&cmd("brew instaa", BREW_UNKNOWN_CMD2)).into_vec();
        assert!(cmds.contains(&"brew install".to_string()));
        assert!(cmds.contains(&"brew uninstall".to_string()));
    }

    #[test]
    fn commands_come_from_brew_installation() {
        mock_run(|spec| {
            assert_eq!(spec.args, ["brew", "--prefix"]);
            Ok(ProcOutput::with_stdout("/opt/brew\n"))
        });
        let dirs = [
            crate::pypath::join("/opt/brew/Homebrew/Library/Taps", &["user"]),
            crate::pypath::join("/opt/brew/Homebrew/Library/Taps/user", &["homebrew-tap"]),
            "/opt/brew/Homebrew/Library/Taps/user/homebrew-tap/cmd".to_string(),
        ];
        mock_is_dir(move |path| dirs.iter().any(|dir| dir == path));
        mock_listdir(|path| match path {
            "/opt/brew/Homebrew/Library/Homebrew/cmd" => Ok(vec!["install.rb".into(), "list.sh".into(), "x.py".into()]),
            "/opt/brew/Homebrew/Library/Taps" => Ok(vec!["user".into(), "file".into()]),
            "/opt/brew/Homebrew/Library/Taps/user" => Ok(vec!["homebrew-tap".into(), "other".into()]),
            "/opt/brew/Homebrew/Library/Taps/user/homebrew-tap/cmd" => Ok(vec!["brew-foo.rb".into(), "bar".into()]),
            _ => Err(io::Error::new(io::ErrorKind::NotFound, "missing")),
        });
        assert_eq!(brew_commands(), ["install", "list", "foo"]);
    }

    #[test]
    fn os_errors_fall_back_to_default_commands() {
        mock_run_stdout("/opt/brew\n");
        mock_listdir(|_| Err(io::Error::new(io::ErrorKind::NotFound, "missing")));
        assert!(brew_commands().contains(&"cask".to_string()));
    }
}
