//! Port of `thefuck/rules/docker_login.py`.

use crate::prelude::*;

fn match_(command: &Command) -> bool {
    for_app(command, &["docker"], |command| {
        command.script.contains("docker")
            && command.output().contains("access denied")
            && command.output().contains("may require 'docker login'")
    })
}

fn get_new_command(command: &Command) -> NewCommand {
    shell().and_(&["docker login", &command.script]).into()
}

pub const RULE: RuleDef = RuleDef::new("docker_login", match_, get_new_command);

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::*;

    #[test]
    fn test_match() {
        let err_response1 = "
    Sending build context to Docker daemon  118.8kB
Step 1/6 : FROM foo/bar:fdb7c6d
pull access denied for foo/bar, repository does not exist or may require 'docker login'
";
        assert!(match_(&cmd("docker build -t artifactory:9090/foo/bar:fdb7c6d .", err_response1)));

        let err_response2 = "
    The push refers to repository [artifactory:9090/foo/bar]
push access denied for foo/bar, repository does not exist or may require 'docker login'
";
        assert!(match_(&cmd("docker push artifactory:9090/foo/bar:fdb7c6d", err_response2)));

        let err_response3 = "
    docker push artifactory:9090/foo/bar:fdb7c6d
The push refers to repository [artifactory:9090/foo/bar]
9c29c7ad209d: Preparing
71f3ad53dfe0: Preparing
f58ee068224c: Preparing
aeddc924d0f7: Preparing
c2040e5d6363: Preparing
4d42df4f350f: Preparing
35723dab26f9: Preparing
71f3ad53dfe0: Pushed
cb95fa0faeb1: Layer already exists
";
        assert!(!match_(&cmd("docker push artifactory:9090/foo/bar:fdb7c6d", err_response3)));
    }

    #[test]
    fn test_get_new_command() {
        assert_eq!(
            get_new_command(&cmd("docker build -t artifactory:9090/foo/bar:fdb7c6d .", "")),
            "docker login && docker build -t artifactory:9090/foo/bar:fdb7c6d ."
        );
        assert_eq!(
            get_new_command(&cmd("docker push artifactory:9090/foo/bar:fdb7c6d", "")),
            "docker login && docker push artifactory:9090/foo/bar:fdb7c6d"
        );
    }
}
