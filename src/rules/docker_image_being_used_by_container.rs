//! Port of `thefuck/rules/docker_image_being_used_by_container.py`.

use crate::prelude::*;

fn match_(command: &Command) -> bool {
    for_app(command, &["docker"], |command| command.output().contains("image is being used by running container"))
}

fn get_new_command(command: &Command) -> NewCommand {
    let output = pystr::strip(command.output());
    let container_id = output.split(' ').next_back().expect("split yields at least one item");
    shell().and_(&[&format!("docker container rm -f {container_id}"), &command.script]).into()
}

pub const RULE: RuleDef = RuleDef::new("docker_image_being_used_by_container", match_, get_new_command);

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::*;

    const ERR_RESPONSE: &str = "Error response from daemon: conflict: unable to delete cd809b04b6ff (cannot be forced) - image is being used by running container e5e2591040d1";

    #[test]
    fn test_match() {
        assert!(match_(&cmd("docker image rm -f cd809b04b6ff", ERR_RESPONSE)));
    }

    #[test]
    fn test_not_match() {
        assert!(!match_(&cmd("docker image rm -f cd809b04b6ff", "bash: docker: command not found")));
    }

    #[test]
    fn test_not_docker_command() {
        assert!(!match_(&cmd("git image rm -f cd809b04b6ff", ERR_RESPONSE)));
    }

    #[test]
    fn test_get_new_command() {
        let err_response = "
        Error response from daemon: conflict: unable to delete cd809b04b6ff (cannot be forced) - image
        is being used by running container e5e2591040d1
        ";
        let result = get_new_command(&cmd("docker image rm -f cd809b04b6ff", err_response));
        assert_eq!(result, "docker container rm -f e5e2591040d1 && docker image rm -f cd809b04b6ff");
    }
}
