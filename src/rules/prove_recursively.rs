//! Port of `thefuck/rules/prove_recursively.py`.

use crate::prelude::*;

fn is_recursive(part: &str) -> bool {
    part == "--recurse" || (!part.starts_with("--") && part.starts_with('-') && part.contains('r'))
}

fn is_dir(part: &str) -> bool {
    !part.starts_with('-') && os::is_dir(part)
}

fn match_(command: &Command) -> bool {
    for_app(command, &["prove"], |command| {
        let parts = pystr::tail(command.script_parts(), 1);
        command.output().contains("NOTESTS")
            && !parts.iter().any(|p| is_recursive(p))
            && parts.iter().any(|p| is_dir(p))
    })
}

fn get_new_command(command: &Command) -> NewCommand {
    let mut parts = command.script_parts().to_vec();
    parts.insert(1.min(parts.len()), "-r".to_string());
    parts.join(" ").into()
}

pub const RULE: RuleDef = RuleDef::new("prove_recursively", match_, get_new_command);

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::*;

    const OUTPUT: &str = "Files=0, Tests=0,  0 wallclock secs ( 0.00 usr +  0.00 sys =  0.00 CPU)\nResult: NOTESTS";

    #[test]
    fn test_match() {
        for script in ["prove -lv t", "prove app/t"] {
            mock_is_dir(|_| true);
            assert!(match_(&cmd(script, OUTPUT)), "{script}");
        }
    }

    #[test]
    fn test_not_match() {
        for (script, isdir_result) in [("prove -lv t", false), ("prove -r t", true), ("prove --recurse t", true)] {
            mock_is_dir(move |_| isdir_result);
            assert!(!match_(&cmd(script, OUTPUT)), "{script}");
        }
    }

    #[test]
    fn test_get_new_command() {
        for (before, after) in [("prove -lv t", "prove -r -lv t"), ("prove t", "prove -r t")] {
            assert_eq!(get_new_command(&cmd(before, OUTPUT)), after, "{before}");
        }
    }
}
