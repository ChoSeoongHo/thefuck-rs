//! Port of `thefuck/rules/mvn_unknown_lifecycle_phase.py`.

use crate::prelude::*;

fn failed_lifecycle(command: &Command) -> Option<pyre::Match<'_>> {
    pyre::search(r#"\[ERROR\] Unknown lifecycle phase "(.+)""#, command.output())
}

fn available_lifecycles(command: &Command) -> Option<pyre::Match<'_>> {
    pyre::search(r"Available lifecycle phases are: (.+) -> \[Help 1\]", command.output())
}

fn match_(command: &Command) -> bool {
    for_app(command, &["mvn"], |command| {
        let failed = failed_lifecycle(command);
        let available = available_lifecycles(command);
        available.is_some() && failed.is_some()
    })
}

fn get_new_command(command: &Command) -> NewCommand {
    match (failed_lifecycle(command), available_lifecycles(command)) {
        (Some(failed), Some(available)) => {
            let phases: Vec<&str> = available.at(1).split(", ").collect();
            let selected = get_close_matches(failed.at(1), &phases);
            replace_command(command, failed.at(1), &selected).into()
        }
        _ => Vec::<String>::new().into(),
    }
}

pub const RULE: RuleDef = RuleDef::new("mvn_unknown_lifecycle_phase", match_, get_new_command);

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::*;

    fn unknown(phase: &str) -> String {
        format!(
            "[ERROR] Unknown lifecycle phase \"{phase}\". You must specify a valid lifecycle phase or a goal in the format <plugin-prefix>:<goal> or <plugin-group-id>:<plugin-artifact-id>[:<plugin-version>]:<goal>. Available lifecycle phases are: validate, initialize, generate-sources, process-sources, generate-resources, process-resources, compile, process-classes, generate-test-sources, process-test-sources, generate-test-resources, process-test-resources, test-compile, process-test-classes, test, prepare-package, package, pre-integration-test, integration-test, post-integration-test, verify, install, deploy, pre-clean, clean, post-clean, pre-site, site, post-site, site-deploy. -> [Help 1]"
        )
    }

    const CLEAN_OUTPUT: &str = "
[INFO] Scanning for projects...[INFO]                                                                         
[INFO] ------------------------------------------------------------------------
[INFO] Building test 0.2
[INFO] ------------------------------------------------------------------------
[INFO] 
[INFO] --- maven-clean-plugin:2.5:clean (default-clean) @ test ---
[INFO] Deleting /home/mlk/code/test/target
[INFO] ------------------------------------------------------------------------
[INFO] BUILD SUCCESS
[INFO] ------------------------------------------------------------------------
[INFO] Total time: 0.477s
[INFO] Finished at: Wed Aug 26 13:05:47 BST 2015
[INFO] Final Memory: 6M/240M
[INFO] ------------------------------------------------------------------------
";

    #[test]
    fn test_match() {
        assert!(match_(&cmd("mvn cle", &unknown("cle"))));
    }

    #[test]
    fn test_not_match() {
        for command in [cmd("mvn clean", CLEAN_OUTPUT), cmd("mvn --help", ""), cmd("mvn -v", "")] {
            assert!(!match_(&command), "{}", command.script);
        }
    }

    #[test]
    fn test_get_new_command() {
        assert_eq!(
            get_new_command(&cmd("mvn cle", &unknown("cle"))),
            NewCommand::from(vec!["mvn clean", "mvn compile"])
        );
        assert_eq!(
            get_new_command(&cmd("mvn claen package", &unknown("claen"))),
            NewCommand::from(vec!["mvn clean package"])
        );
    }
}
