//! Port of `thefuck/rules/mvn_no_command.py`.

use crate::prelude::*;

fn match_(command: &Command) -> bool {
    for_app(command, &["mvn"], |command| command.output().contains("No goals have been specified for this build"))
}

fn get_new_command(command: &Command) -> NewCommand {
    vec![format!("{} clean package", command.script), format!("{} clean install", command.script)].into()
}

pub const RULE: RuleDef = RuleDef::new("mvn_no_command", match_, get_new_command);

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::*;

    const NO_GOALS: &str = "[ERROR] No goals have been specified for this build. You must specify a valid lifecycle phase or a goal in the format <plugin-prefix>:<goal> or <plugin-group-id>:<plugin-artifact-id>[:<plugin-version>]:<goal>. Available lifecycle phases are: validate, initialize, generate-sources, process-sources, generate-resources, process-resources, compile, process-classes, generate-test-sources, process-test-sources, generate-test-resources, process-test-resources, test-compile, process-test-classes, test, prepare-package, package, pre-integration-test, integration-test, post-integration-test, verify, install, deploy, pre-clean, clean, post-clean, pre-site, site, post-site, site-deploy. -> [Help 1]";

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
        assert!(match_(&cmd("mvn", NO_GOALS)));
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
            get_new_command(&cmd("mvn", NO_GOALS)),
            NewCommand::from(vec!["mvn clean package", "mvn clean install"])
        );
        assert_eq!(
            get_new_command(&cmd("mvn -N", NO_GOALS)),
            NewCommand::from(vec!["mvn -N clean package", "mvn -N clean install"])
        );
    }
}
