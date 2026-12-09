//! Port of `thefuck/rules/mkdir_p.py`.

use crate::prelude::*;

fn match_(command: &Command) -> bool {
    sudo_support(command, |command| {
        command.script.contains("mkdir") && command.output().contains("No such file or directory")
    })
}

fn get_new_command(command: &Command) -> NewCommand {
    sudo_support(command, |command| pyre::sub(r"\bmkdir (.*)", r"mkdir -p \1", &command.script).into())
}

pub const RULE: RuleDef = RuleDef::new("mkdir_p", match_, get_new_command);

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::*;

    #[test]
    fn test_match() {
        for command in [
            cmd("mkdir foo/bar/baz", "mkdir: foo/bar: No such file or directory"),
            cmd("./bin/hdfs dfs -mkdir foo/bar/baz", "mkdir: `foo/bar/baz': No such file or directory"),
            cmd("hdfs dfs -mkdir foo/bar/baz", "mkdir: `foo/bar/baz': No such file or directory"),
        ] {
            assert!(match_(&command), "{}", command.script);
        }
    }

    #[test]
    fn test_not_match() {
        for command in [
            cmd("mkdir foo/bar/baz", ""),
            cmd("mkdir foo/bar/baz", "foo bar baz"),
            cmd("hdfs dfs -mkdir foo/bar/baz", ""),
            cmd("./bin/hdfs dfs -mkdir foo/bar/baz", ""),
            cmd("", ""),
        ] {
            assert!(!match_(&command), "{}", command.script);
        }
    }

    #[test]
    fn test_get_new_command() {
        for (script, new_command) in [
            ("mkdir foo/bar/baz", "mkdir -p foo/bar/baz"),
            ("hdfs dfs -mkdir foo/bar/baz", "hdfs dfs -mkdir -p foo/bar/baz"),
            ("./bin/hdfs dfs -mkdir foo/bar/baz", "./bin/hdfs dfs -mkdir -p foo/bar/baz"),
        ] {
            assert_eq!(get_new_command(&cmd(script, "")), new_command, "{script}");
        }
    }
}
