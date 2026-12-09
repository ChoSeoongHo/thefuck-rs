//! Port of `thefuck/rules/brew_cask_dependency.py`.

use crate::prelude::*;
use crate::specific::brew::brew_available;

fn match_(command: &Command) -> bool {
    for_app(command, &["brew"], |command| {
        command.script_parts().iter().any(|p| p == "install") && command.output().contains("brew cask install")
    })
}

fn get_cask_install_lines(output: &str) -> Vec<String> {
    output
        .split('\n')
        .map(pystr::strip)
        .filter(|line| line.starts_with("brew cask install"))
        .map(str::to_string)
        .collect()
}

fn get_script_for_brew_cask(output: &str) -> String {
    let cask_install_lines = get_cask_install_lines(output);
    if cask_install_lines.len() > 1 {
        let lines: Vec<&str> = cask_install_lines.iter().map(String::as_str).collect();
        shell().and_(&lines)
    } else {
        pystr::at(&cask_install_lines, 0).clone()
    }
}

fn get_new_command(command: &Command) -> NewCommand {
    let brew_cask_script = get_script_for_brew_cask(command.output());
    shell().and_(&[&brew_cask_script, &command.script]).into()
}

pub const RULE: RuleDef =
    RuleDef { enabled_by_default: brew_available, ..RuleDef::new("brew_cask_dependency", match_, get_new_command) };

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::*;

    const OUTPUT: &str = "sshfs: OsxfuseRequirement unsatisfied!

You can install with Homebrew-Cask:
  brew cask install osxfuse

You can download from:
  https://osxfuse.github.io/
Error: An unsatisfied requirement failed this build.";

    #[test]
    fn test_match() {
        assert!(match_(&cmd("brew install sshfs", OUTPUT)));
    }

    #[test]
    fn test_not_match() {
        for (script, output) in [("brew link sshfs", OUTPUT), ("cat output", OUTPUT), ("brew install sshfs", "")] {
            assert!(!match_(&cmd(script, output)), "{script}");
        }
    }

    #[test]
    fn test_get_new_command() {
        assert_eq!(
            get_new_command(&cmd("brew install sshfs", OUTPUT)),
            "brew cask install osxfuse && brew install sshfs"
        );
    }

    #[test]
    fn multiple_cask_lines_are_chained() {
        let output = "  brew cask install a\n  brew cask install b\n";
        assert_eq!(
            get_new_command(&cmd("brew install x", output)),
            "brew cask install a && brew cask install b && brew install x"
        );
    }

    #[test]
    fn enabled_only_with_brew() {
        mock_which(|name| (name == "brew").then(|| "/usr/local/bin/brew".to_string()));
        assert!((RULE.enabled_by_default)());
        mock_which(|_| None);
        assert!(!(RULE.enabled_by_default)());
    }
}
