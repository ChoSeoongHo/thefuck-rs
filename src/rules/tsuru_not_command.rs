//! Port of `thefuck/rules/tsuru_not_command.py`.

use crate::prelude::*;

fn match_(command: &Command) -> bool {
    for_app(command, &["tsuru"], |command| {
        command.output().contains(" is not a tsuru command. See \"tsuru help\".")
            && command.output().contains("\nDid you mean?\n\t")
    })
}

fn get_new_command(command: &Command) -> NewCommand {
    let found = pyre::findall(r#"tsuru: "([^"]*)" is not a tsuru command"#, command.output());
    let broken_cmd = pystr::at(&found, 0);
    replace_command(command, broken_cmd, &get_all_matched_commands_default(command.output())).into()
}

pub const RULE: RuleDef = RuleDef::new("tsuru_not_command", match_, get_new_command);

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::*;

    fn out(broken: &str, suggestions: &[&str]) -> String {
        let mut s = format!("tsuru: \"{broken}\" is not a tsuru command. See \"tsuru help\".\n\nDid you mean?\n");
        for suggestion in suggestions {
            s.push_str(&format!("\t{suggestion}\n"));
        }
        s
    }

    #[test]
    fn test_match() {
        for (script, suggestions) in [
            ("tsuru log", vec!["app-log", "login", "logout"]),
            ("tsuru app-l", vec!["app-list", "app-log"]),
            ("tsuru user-list", vec!["team-user-list"]),
            ("tsuru targetlist", vec!["target-list"]),
        ] {
            assert!(match_(&cmd(script, &out("tchururu", &suggestions))), "{script}");
        }
    }

    #[test]
    fn test_not_match() {
        let platform_list =
            "- java\n- logstashgiro\n- newnode\n- nodejs\n- php\n- python\n- python3\n- ruby\n- ruby20\n- static\n";
        for (script, output) in [
            ("tsuru tchururu", out("tchururu", &[])),
            ("tsuru version", "tsuru version 0.16.0.".to_string()),
            ("tsuru help", "tsuru version 0.16.0.\n\nUsage: tsuru command [args]\n".to_string()),
            ("tsuru platform-list", platform_list.to_string()),
            ("tsuru env-get", "Error: App thefuck not found.".to_string()),
        ] {
            assert!(!match_(&cmd(script, &output)), "{script}");
        }
    }

    #[test]
    fn test_get_new_command() {
        for (script, broken, suggestions, new_commands) in [
            (
                "tsuru log",
                "log",
                vec!["app-log", "login", "logout"],
                vec!["tsuru login", "tsuru logout", "tsuru app-log"],
            ),
            ("tsuru app-l", "app-l", vec!["app-list", "app-log"], vec!["tsuru app-log", "tsuru app-list"]),
            ("tsuru user-list", "user-list", vec!["team-user-list"], vec!["tsuru team-user-list"]),
            ("tsuru targetlist", "targetlist", vec!["target-list"], vec!["tsuru target-list"]),
        ] {
            assert_eq!(get_new_command(&cmd(script, &out(broken, &suggestions))), new_commands, "{script}");
        }
    }
}
