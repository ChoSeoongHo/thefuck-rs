//! Port of `thefuck/rules/ln_no_hard_link.py`.

use crate::prelude::*;

fn match_(command: &Command) -> bool {
    sudo_support(command, |command| {
        command.output().ends_with("hard link not allowed for directory")
            && pystr::at(command.script_parts(), 0) == "ln"
    })
}

fn get_new_command(command: &Command) -> NewCommand {
    sudo_support(command, |command| pyre::sub(r"^ln ", "ln -s ", &command.script).into())
}

pub const RULE: RuleDef = RuleDef::new("ln_no_hard_link", match_, get_new_command);

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::*;

    const ERROR: &str = "hard link not allowed for directory";

    #[test]
    fn test_match() {
        for (script, output) in [
            ("ln barDir barLink", "ln: ‘barDir’: {}"),
            ("sudo ln a b", "ln: ‘a’: {}"),
            ("sudo ln -nbi a b", "ln: ‘a’: {}"),
        ] {
            assert!(match_(&cmd(script, &output.replace("{}", ERROR))), "{script}");
        }
    }

    #[test]
    fn test_not_match() {
        for (script, output) in
            [("", ""), ("ln a b", "... hard link"), ("sudo ln a b", "... hard link"), ("a b", ERROR)]
        {
            assert!(!match_(&cmd(script, output)), "{script}");
        }
    }

    #[test]
    fn test_get_new_command() {
        for (script, result) in [
            ("ln barDir barLink", "ln -s barDir barLink"),
            ("sudo ln barDir barLink", "sudo ln -s barDir barLink"),
            ("sudo ln -nbi a b", "sudo ln -s -nbi a b"),
            ("ln -nbi a b && ls", "ln -s -nbi a b && ls"),
            ("ln a ln", "ln -s a ln"),
            ("sudo ln a ln", "sudo ln -s a ln"),
        ] {
            assert_eq!(get_new_command(&cmd(script, "")), result, "{script}");
        }
    }
}
