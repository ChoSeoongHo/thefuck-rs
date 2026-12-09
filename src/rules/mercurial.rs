//! Port of `thefuck/rules/mercurial.py`.

use crate::prelude::*;

fn extract_possibilities(command: &Command) -> Vec<String> {
    let possib = pyre::findall(r"\n\(did you mean one of ([^\?]+)\?\)", command.output());
    if let Some(first) = possib.first() {
        return first.split(", ").map(str::to_string).collect();
    }
    let possib = pyre::findall(r"\n    ([^$]+)$", command.output());
    if let Some(first) = possib.first() {
        return first.split(' ').map(str::to_string).collect();
    }
    possib
}

fn match_(command: &Command) -> bool {
    for_app(command, &["hg"], |command| {
        let output = command.output();
        (output.contains("hg: unknown command") && output.contains("(did you mean one of "))
            || (output.contains("hg: command '") && output.contains("' is ambiguous:"))
    })
}

fn get_new_command(command: &Command) -> NewCommand {
    let mut script = command.script_parts().to_vec();
    let possibilities = extract_possibilities(command);
    if script.len() < 2 {
        panic!("IndexError: list index out of range");
    }
    script[1] = get_closest(&script[1], &possibilities);
    script.join(" ").into()
}

pub const RULE: RuleDef = RuleDef::new("mercurial", match_, get_new_command);

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::*;

    fn unknown(cmd_name: &str, possibilities: &str) -> String {
        format!("hg: unknown command '{cmd_name}'\n(did you mean one of {possibilities}?)")
    }

    const AMBIGUOUS_LIST: &str = "hg: command 're' is ambiguous:\n    rebase recover remove rename resolve revert";
    const AMBIGUOUS_LOG: &str = "hg: command 're' is ambiguous:\n(did you mean one of log?)";

    fn positive() -> Vec<(Command, Vec<&'static str>, &'static str)> {
        let all = vec!["rebase", "recover", "remove", "rename", "resolve", "revert"];
        vec![
            (cmd("hg base", &unknown("base", "blame, phase, rebase")), vec!["blame", "phase", "rebase"], "hg rebase"),
            (cmd("hg branchch", &unknown("branchch", "branch, branches")), vec!["branch", "branches"], "hg branch"),
            (cmd("hg vert", &unknown("vert", "revert")), vec!["revert"], "hg revert"),
            (cmd("hg lgo -r tip", AMBIGUOUS_LOG), vec!["log"], "hg log -r tip"),
            (cmd("hg rerere", &unknown("rerere", "revert")), vec!["revert"], "hg revert"),
            (cmd("hg re", AMBIGUOUS_LIST), all.clone(), "hg rebase"),
            (cmd("hg re re", AMBIGUOUS_LIST), all, "hg rebase re"),
        ]
    }

    #[test]
    fn test_match() {
        for (command, _, _) in positive() {
            assert!(match_(&command), "{}", command.script);
        }
    }

    #[test]
    fn test_not_match() {
        let basic = "\nMercurial Distributed SCM\n\nbasic commands:";
        for command in [
            cmd("hg", basic),
            cmd("hg asdf", &format!("hg: unknown command 'asdf'{basic}")),
            cmd("hg qwer", &format!("hg: unknown command 'qwer'{basic}")),
            cmd("hg me", "\nabort: no repository found in './thefuck' (.hg not found)!"),
            cmd("hg reb", "\nabort: no repository found in './thefuck' (.hg not found)!"),
            cmd("hg co", "\nabort: no repository found in './thefuck' (.hg not found)!"),
        ] {
            assert!(!match_(&command), "{}", command.script);
        }
    }

    #[test]
    fn test_extract_possibilities() {
        for (command, possibilities, _) in positive() {
            assert_eq!(extract_possibilities(&command), possibilities, "{}", command.script);
        }
    }

    #[test]
    fn test_get_new_command() {
        for (command, _, new_command) in positive() {
            assert_eq!(get_new_command(&command), new_command, "{}", command.script);
        }
    }
}
