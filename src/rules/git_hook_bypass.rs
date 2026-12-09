//! Port of `thefuck/rules/git_hook_bypass.py`.

use crate::prelude::*;

const HOOKED_COMMANDS: [&str; 3] = ["am", "commit", "push"];

fn match_(command: &Command) -> bool {
    git_support(command, |command| {
        HOOKED_COMMANDS.iter().any(|hooked| command.script_parts().iter().any(|p| p == hooked))
    })
}

fn get_new_command(command: &Command) -> NewCommand {
    git_support(command, |command| {
        let hooked_command = HOOKED_COMMANDS
            .iter()
            .find(|hooked| command.script_parts().iter().any(|p| p == *hooked))
            .unwrap_or_else(|| panic!("StopIteration"));
        replace_argument(&command.script, hooked_command, &format!("{hooked_command} --no-verify")).into()
    })
}

pub const RULE: RuleDef =
    RuleDef { priority: 1100, requires_output: false, ..RuleDef::new("git_hook_bypass", match_, get_new_command) };

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::*;

    #[test]
    fn test_match() {
        for script in ["git am", "git commit", "git commit -m 'foo bar'", "git push", "git push -u foo bar"] {
            assert!(match_(&cmd(script, "")), "{script}");
        }
    }

    #[test]
    fn test_not_match() {
        for script in ["git add foo", "git status", "git diff foo bar"] {
            assert!(!match_(&cmd(script, "")), "{script}");
        }
    }

    #[test]
    fn test_get_new_command() {
        for (script, new_command) in [
            ("git am", "git am --no-verify"),
            ("git commit", "git commit --no-verify"),
            ("git commit -m 'foo bar'", "git commit --no-verify -m 'foo bar'"),
            ("git push", "git push --no-verify"),
            ("git push -p", "git push --no-verify -p"),
        ] {
            assert_eq!(get_new_command(&cmd(script, "")), new_command, "{script}");
        }
    }

    #[test]
    fn test_attributes() {
        assert_eq!(RULE.priority, 1100);
        const { assert!(!RULE.requires_output) };
        assert!(match_(&Command::with_output("git commit", None)));
    }
}
