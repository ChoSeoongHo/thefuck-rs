//! Port of `thefuck/rules/touch.py`.

use crate::prelude::*;

fn match_(command: &Command) -> bool {
    for_app(command, &["touch"], |command| command.output().contains("No such file or directory"))
}

fn get_new_command(command: &Command) -> NewCommand {
    let found = pyre::findall(r"touch: (?:cannot touch ')?(.+)/.+'?:", command.output());
    let path = pystr::at(&found, 0);
    shell().and_(&[&format!("mkdir -p {path}"), &command.script]).into()
}

pub const RULE: RuleDef = RuleDef::new("touch", match_, get_new_command);

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::*;

    fn output(is_bsd: bool) -> &'static str {
        if is_bsd {
            "touch: /a/b/c: No such file or directory"
        } else {
            "touch: cannot touch '/a/b/c': No such file or directory"
        }
    }

    #[test]
    fn test_match() {
        for is_bsd in [false, true] {
            assert!(match_(&cmd("touch /a/b/c", output(is_bsd))), "{is_bsd}");
        }
    }

    #[test]
    fn test_not_match() {
        assert!(!match_(&cmd("touch /a/b/c", "")));
        assert!(!match_(&cmd("ls /a/b/c", output(false))));
    }

    #[test]
    fn test_get_new_command() {
        for is_bsd in [false, true] {
            assert_eq!(
                get_new_command(&cmd("touch /a/b/c", output(is_bsd))),
                "mkdir -p /a/b && touch /a/b/c",
                "{is_bsd}"
            );
        }
    }
}
