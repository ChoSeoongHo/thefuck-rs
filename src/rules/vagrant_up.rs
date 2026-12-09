//! Port of `thefuck/rules/vagrant_up.py`.

use crate::prelude::*;

fn match_(command: &Command) -> bool {
    for_app(command, &["vagrant"], |command| command.output().to_lowercase().contains("run `vagrant up`"))
}

fn get_new_command(command: &Command) -> NewCommand {
    let cmds = command.script_parts();
    let machine = if cmds.len() >= 3 { Some(&cmds[2]) } else { None };

    let sh = shell();
    let start_all_instances = sh.and_(&["vagrant up", &command.script]);
    match machine {
        None => start_all_instances.into(),
        Some(machine) => {
            vec![sh.and_(&[&format!("vagrant up {machine}"), &command.script]), start_all_instances].into()
        }
    }
}

pub const RULE: RuleDef = RuleDef::new("vagrant_up", match_, get_new_command);

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::*;

    const SSH_OUT: &str = "VM must be running to open SSH connection. Run `vagrant up`\nto start the virtual machine.";
    const RDP_OUT: &str = "VM must be created before running this command. Run `vagrant up` first.";

    #[test]
    fn test_match() {
        for (script, output) in [
            ("vagrant ssh", SSH_OUT),
            ("vagrant ssh devbox", SSH_OUT),
            ("vagrant rdp", RDP_OUT),
            ("vagrant rdp devbox", RDP_OUT),
        ] {
            assert!(match_(&cmd(script, output)), "{script}");
        }
    }

    #[test]
    fn test_not_match() {
        for (script, output) in [
            ("vagrant ssh", ""),
            (
                "vagrant ssh jeff",
                "The machine with the name 'jeff' was not found configured for this Vagrant environment.",
            ),
            (
                "vagrant ssh",
                "A Vagrant environment or target machine is required to run this command. Run `vagrant init` to create a new Vagrant environment. Or, get an ID of a target machine from `vagrant global-status` to run this command on. A final option is to change to a directory with a Vagrantfile and to try again.",
            ),
            ("", ""),
        ] {
            assert!(!match_(&cmd(script, output)), "{script}");
        }
    }

    #[test]
    fn test_get_new_command() {
        assert_eq!(get_new_command(&cmd("vagrant ssh", SSH_OUT)), "vagrant up && vagrant ssh");
        assert_eq!(
            get_new_command(&cmd("vagrant ssh devbox", SSH_OUT)),
            vec!["vagrant up devbox && vagrant ssh devbox", "vagrant up && vagrant ssh devbox"]
        );
        assert_eq!(get_new_command(&cmd("vagrant rdp", RDP_OUT)), "vagrant up && vagrant rdp");
        assert_eq!(
            get_new_command(&cmd("vagrant rdp devbox", RDP_OUT)),
            vec!["vagrant up devbox && vagrant rdp devbox", "vagrant up && vagrant rdp devbox"]
        );
    }
}
