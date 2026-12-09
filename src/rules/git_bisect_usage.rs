//! Port of `thefuck/rules/git_bisect_usage.py`.

use crate::prelude::*;

fn match_(command: &Command) -> bool {
    git_support(command, |command| {
        command.script_parts().iter().any(|p| p == "bisect") && command.output().contains("usage: git bisect")
    })
}

fn get_new_command(command: &Command) -> NewCommand {
    git_support(command, |command| {
        let broken = pystr::at(&pyre::findall(r"git bisect ([^ $]*).*", &command.script), 0).clone();
        let usage = pystr::at(&pyre::findall(r"usage: git bisect \[([^\]]+)\]", command.output()), 0).clone();
        replace_command(command, &broken, &usage.split('|').collect::<Vec<_>>()).into()
    })
}

pub const RULE: RuleDef = RuleDef::new("git_bisect_usage", match_, get_new_command);

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::*;

    const OUTPUT: &str =
        "usage: git bisect [help|start|bad|good|new|old|terms|skip|next|reset|visualize|replay|log|run]";

    #[test]
    fn test_match() {
        for script in ["git bisect strt", "git bisect rset", "git bisect goood"] {
            assert!(match_(&cmd(script, OUTPUT)), "{script}");
        }
    }

    #[test]
    fn test_not_match() {
        for script in ["git bisect", "git bisect start", "git bisect good"] {
            assert!(!match_(&cmd(script, "")), "{script}");
        }
    }

    #[test]
    fn test_get_new_command() {
        for (script, new_cmd) in [
            ("git bisect goood", ["good", "old", "log"]),
            ("git bisect strt", ["start", "terms", "reset"]),
            ("git bisect rset", ["reset", "next", "start"]),
        ] {
            let expected: Vec<String> = new_cmd.iter().map(|c| format!("git bisect {c}")).collect();
            assert_eq!(get_new_command(&cmd(script, OUTPUT)), expected, "{script}");
        }
    }
}
