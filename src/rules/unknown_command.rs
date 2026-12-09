//! Port of `thefuck/rules/unknown_command.py`.

use crate::prelude::*;

fn match_(command: &Command) -> bool {
    pyre::search(r"([^:]*): Unknown command.*", command.output()).is_some()
        && pyre::search(r"Did you mean ([^?]*)?", command.output()).is_some()
}

fn get_new_command(command: &Command) -> NewCommand {
    let found = pyre::findall(r"([^:]*): Unknown command.*", command.output());
    let broken_cmd = pystr::at(&found, 0);
    let matched = pyre::findall(r"Did you mean ([^?]*)?", command.output());
    replace_command(command, broken_cmd, &matched).into()
}

pub const RULE: RuleDef = RuleDef::new("unknown_command", match_, get_new_command);

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::*;

    const DASH: &str = "ls: Unknown command\nDid you mean -ls?  This command begins with a dash.";

    #[test]
    fn test_match() {
        for script in ["./bin/hdfs dfs ls", "hdfs dfs ls", "hdfs dfs ls /foo/bar"] {
            assert!(match_(&cmd(script, DASH)), "{script}");
        }
    }

    #[test]
    fn test_not_match() {
        for script in ["./bin/hdfs dfs -ls", "./bin/hdfs dfs -ls /foo/bar", "hdfs dfs -ls -R /foo/bar", ""] {
            assert!(!match_(&cmd(script, "")), "{script}");
        }
    }

    #[test]
    fn test_get_new_command() {
        let rm = "rm: Unknown command\nDid you mean -rm?  This command begins with a dash.";
        for (script, output, new_command) in [
            ("hdfs dfs ls", DASH, "hdfs dfs -ls"),
            ("hdfs dfs rm /foo/bar", rm, "hdfs dfs -rm /foo/bar"),
            ("./bin/hdfs dfs ls -R /foo/bar", DASH, "./bin/hdfs dfs -ls -R /foo/bar"),
            ("./bin/hdfs dfs -Dtest=fred ls -R /foo/bar", DASH, "./bin/hdfs dfs -Dtest=fred -ls -R /foo/bar"),
        ] {
            assert_eq!(get_new_command(&cmd(script, output)), vec![new_command], "{script}");
        }
    }
}
