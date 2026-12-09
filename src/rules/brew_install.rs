//! Port of `thefuck/rules/brew_install.py`.

use crate::prelude::*;
use crate::specific::brew::brew_available;

fn get_suggestions(s: &str) -> Vec<String> {
    s.replace(" or ", ", ").split(", ").map(str::to_string).collect()
}

fn match_(command: &Command) -> bool {
    for_app_at_least(command, &["brew"], 2, |command| {
        command.script.contains("install")
            && command.output().contains("No available formula")
            && command.output().contains("Did you mean")
    })
}

fn get_new_command(command: &Command) -> NewCommand {
    let matcher = pyre::search(
        "Warning: No available formula with the name \"(?:[^\"]+)\". Did you mean (.+)\\?",
        command.output(),
    )
    .unwrap_or_else(|| panic!("AttributeError: 'NoneType' object has no attribute 'group'"));
    let suggestions = get_suggestions(matcher.at(1));
    suggestions.iter().map(|formula| format!("brew install {formula}")).collect::<Vec<_>>().into()
}

pub const RULE: RuleDef =
    RuleDef { enabled_by_default: brew_available, ..RuleDef::new("brew_install", match_, get_new_command) };

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::*;

    const ONE: &str = "Warning: No available formula with the name \"giss\". Did you mean gist?";
    const TWO: &str =
        "Warning: No available formula with the name \"elasticserar\". Did you mean elasticsearch or elasticsearch@6?";
    const THREE: &str = "Warning: No available formula with the name \"gitt\". Did you mean git, gitg or gist?";
    const INSTALL_NO_ARGUMENT: &str = "Install a formula or cask. Additional options specific to a formula may be";
    const ALREADY_INSTALLED: &str = "Warning: git-2.3.5 already installed";

    #[test]
    fn test_suggestions() {
        assert_eq!(get_suggestions("one"), vec!["one"]);
        assert_eq!(get_suggestions("one or two"), vec!["one", "two"]);
        assert_eq!(get_suggestions("one, two or three"), vec!["one", "two", "three"]);
    }

    #[test]
    fn test_match() {
        assert!(match_(&cmd("brew install giss", ONE)));
        assert!(match_(&cmd("brew install elasticserar", TWO)));
        assert!(match_(&cmd("brew install gitt", THREE)));
        assert!(!match_(&cmd("brew install git", ALREADY_INSTALLED)));
        assert!(!match_(&cmd("brew install", INSTALL_NO_ARGUMENT)));
    }

    #[test]
    fn test_get_new_command() {
        assert_eq!(get_new_command(&cmd("brew install giss", ONE)), vec!["brew install gist"]);
        assert_eq!(
            get_new_command(&cmd("brew install elasticsear", TWO)),
            vec!["brew install elasticsearch", "brew install elasticsearch@6"]
        );
        assert_eq!(
            get_new_command(&cmd("brew install gitt", THREE)),
            vec!["brew install git", "brew install gitg", "brew install gist"]
        );

        assert_ne!(get_new_command(&cmd("brew install aa", ONE)), "brew install aha");
    }
}
