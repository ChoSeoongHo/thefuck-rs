//! Port of `thefuck/rules/git_checkout.py`.

use crate::prelude::*;

fn match_(command: &Command) -> bool {
    git_support(command, |command| {
        command.output().contains("did not match any file(s) known to git")
            && !command.output().contains("Did you forget to 'git add'?")
    })
}

fn get_branches() -> Vec<String> {
    let proc = os::run(&os::ProcSpec::new(&["git", "branch", "-a", "--no-color", "--no-column"]))
        .unwrap_or_else(|e| os::raise(e));
    let mut branches = Vec::new();
    for mut line in proc.stdout_lines() {
        // Remote HEAD like `  remotes/origin/HEAD -> origin/master`
        if line.contains("->") {
            continue;
        }
        if line.starts_with('*') {
            line = pystr::at(&line.split(' ').collect::<Vec<_>>(), 1).to_string();
        }
        if pystr::strip(&line).starts_with("remotes/") {
            line = line.split('/').skip(2).collect::<Vec<_>>().join("/");
        }
        branches.push(pystr::strip(&line).to_string());
    }
    branches
}

fn get_new_command(command: &Command) -> NewCommand {
    git_support(command, |command| {
        let found =
            pyre::findall(r"error: pathspec '([^']*)' did not match any file\(s\) known to git", command.output());
        let missing_file = pystr::at(&found, 0).clone();
        let closest_branch = get_closest_opt(&missing_file, &get_branches(), 0.6, false);

        let mut new_commands = Vec::new();
        if let Some(closest_branch) = closest_branch.filter(|b| !b.is_empty()) {
            new_commands.push(replace_argument(&command.script, &missing_file, &closest_branch));
        }
        if pystr::at(command.script_parts(), 1) == "checkout" {
            new_commands.push(replace_argument(&command.script, "checkout", "checkout -b"));
        }
        if new_commands.is_empty() {
            new_commands.push(shell().and_(&[&format!("git branch {missing_file}"), &command.script]));
        }
        new_commands.into()
    })
}

pub const RULE: RuleDef = RuleDef::new("git_checkout", match_, get_new_command);

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::*;

    fn did_not_match(target: &str, did_you_forget: bool) -> String {
        let error = format!("error: pathspec '{target}' did not match any file(s) known to git.");
        if did_you_forget { format!("{error}\nDid you forget to 'git add'?'") } else { error }
    }

    #[test]
    fn test_match() {
        for script in ["git checkout unknown", "git commit unknown"] {
            assert!(match_(&cmd(script, &did_not_match("unknown", false))), "{script}");
        }
    }

    #[test]
    fn test_not_match() {
        assert!(!match_(&cmd("git submodule update unknown", &did_not_match("unknown", true))));
        assert!(!match_(&cmd("git checkout known", "")));
        assert!(!match_(&cmd("git commit known", "")));
    }

    #[test]
    fn test_get_branches() {
        for (branches, branch_list) in [
            ("", vec![]),
            ("* master", vec!["master"]),
            ("  remotes/origin/master", vec!["master"]),
            ("  remotes/origin/test/1", vec!["test/1"]),
            ("  remotes/origin/test/1/2/3", vec!["test/1/2/3"]),
            ("  test/1", vec!["test/1"]),
            ("  test/1/2/3", vec!["test/1/2/3"]),
            ("  remotes/origin/HEAD -> origin/master", vec![]),
            ("  just-another-branch", vec!["just-another-branch"]),
            ("* master\n  just-another-branch", vec!["master", "just-another-branch"]),
            (
                "* master\n  remotes/origin/master\n  just-another-branch",
                vec!["master", "master", "just-another-branch"],
            ),
        ] {
            mock_run_stdout(branches);
            assert_eq!(get_branches(), branch_list, "{branches:?}");
        }
    }

    #[test]
    fn test_get_new_command() {
        for (branches, script, target, new_command) in [
            ("", "git checkout unknown", "unknown", vec!["git checkout -b unknown"]),
            ("", "git commit unknown", "unknown", vec!["git branch unknown && git commit unknown"]),
            (
                "  test-random-branch-123",
                "git checkout tst-rdm-brnch-123",
                "tst-rdm-brnch-123",
                vec!["git checkout test-random-branch-123", "git checkout -b tst-rdm-brnch-123"],
            ),
            (
                "  test-random-branch-123",
                "git commit tst-rdm-brnch-123",
                "tst-rdm-brnch-123",
                vec!["git commit test-random-branch-123"],
            ),
        ] {
            mock_run_stdout(branches);
            assert_eq!(get_new_command(&cmd(script, &did_not_match(target, false))), new_command, "{script}");
        }
    }
}
