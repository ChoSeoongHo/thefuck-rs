//! Port of `thefuck/rules/git_add.py`.

use crate::prelude::*;

fn get_missing_file(command: &Command) -> Option<String> {
    let key = format!("{:?}", (&command.script, &command.output));
    memoize("git_add._get_missing_file", &key, || {
        let found =
            pyre::findall(r"error: pathspec '([^']*)' did not match any file\(s\) known to git.", command.output());
        let pathspec = pystr::at(&found, 0);
        os::exists(pathspec).then(|| pathspec.clone())
    })
}

fn match_(command: &Command) -> bool {
    git_support(command, |command| {
        command.output().contains("did not match any file(s) known to git.")
            && get_missing_file(command).is_some_and(|f| !f.is_empty())
    })
}

fn get_new_command(command: &Command) -> NewCommand {
    git_support(command, |command| {
        let missing_file = get_missing_file(command).unwrap_or_else(|| "None".to_string());
        shell().and_(&[&format!("git add -- {missing_file}"), &command.script]).into()
    })
}

pub const RULE: RuleDef = RuleDef::new("git_add", match_, get_new_command);

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::*;

    fn output(target: &str) -> String {
        format!("error: pathspec '{target}' did not match any file(s) known to git.")
    }

    #[test]
    fn test_match() {
        mock_exists(|_| true);
        for (script, target) in [("git submodule update unknown", "unknown"), ("git commit unknown", "unknown")] {
            assert!(match_(&cmd(script, &output(target))), "{script}");
        }
    }

    #[test]
    fn test_not_match() {
        for (script, target, exists) in [
            ("git submodule update known", "", true),
            ("git commit known", "", true),
            ("git submodule update known", "<function output>", false),
        ] {
            mock_exists(move |_| exists);
            assert!(!match_(&cmd(script, &output(target))), "{script}");
        }
    }

    #[test]
    fn test_get_new_command() {
        mock_exists(|_| true);
        for (script, target, new_command) in [
            ("git submodule update unknown", "unknown", "git add -- unknown && git submodule update unknown"),
            ("git commit unknown", "unknown", "git add -- unknown && git commit unknown"),
        ] {
            assert_eq!(get_new_command(&cmd(script, &output(target))), new_command);
        }
    }
}
