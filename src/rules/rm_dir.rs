//! Port of `thefuck/rules/rm_dir.py`.

use crate::prelude::*;

fn match_(command: &Command) -> bool {
    sudo_support(command, |command| {
        command.script.contains("rm") && command.output().to_lowercase().contains("is a directory")
    })
}

fn get_new_command(command: &Command) -> NewCommand {
    sudo_support(command, |command| {
        let arguments = if command.script.contains("hdfs") { "-r" } else { "-rf" };
        pyre::sub("\\brm (.*)", &format!("rm {arguments} \\1"), &command.script).into()
    })
}

pub const RULE: RuleDef = RuleDef::new("rm_dir", match_, get_new_command);

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::*;

    #[test]
    fn test_match() {
        for (script, output) in [
            ("rm foo", "rm: foo: is a directory"),
            ("rm foo", "rm: foo: Is a directory"),
            ("hdfs dfs -rm foo", "rm: `foo`: Is a directory"),
            ("./bin/hdfs dfs -rm foo", "rm: `foo`: Is a directory"),
        ] {
            assert!(match_(&cmd(script, output)), "{script}");
        }
    }

    #[test]
    fn test_not_match() {
        for script in ["rm foo", "hdfs dfs -rm foo", "./bin/hdfs dfs -rm foo", ""] {
            assert!(!match_(&cmd(script, "")), "{script}");
        }
    }

    #[test]
    fn test_get_new_command() {
        for (script, new_command) in [("rm foo", "rm -rf foo"), ("hdfs dfs -rm foo", "hdfs dfs -rm -r foo")] {
            assert_eq!(get_new_command(&cmd(script, "")), new_command, "{script}");
        }
    }

    #[test]
    fn test_sudo() {
        assert_eq!(get_new_command(&cmd("sudo rm foo", "")), "sudo rm -rf foo");
    }
}
