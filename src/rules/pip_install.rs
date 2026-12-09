//! Port of `thefuck/rules/pip_install.py`.

use crate::prelude::*;

fn match_(command: &Command) -> bool {
    sudo_support(command, |command| {
        for_app(command, &["pip"], |command| {
            command.script.contains("pip install") && command.output().contains("Permission denied")
        })
    })
}

fn get_new_command(command: &Command) -> NewCommand {
    if !command.script.contains("--user") {
        // add --user (attempt 1)
        return command.script.replace(" install ", " install --user ").into();
    }

    // since --user didn't fix things, let's try sudo (attempt 2)
    format!("sudo {}", command.script.replace(" --user", "")).into()
}

pub const RULE: RuleDef = RuleDef::new("pip_install", match_, get_new_command);

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::*;

    #[test]
    fn test_match() {
        let response1 = "
    Could not install packages due to an EnvironmentError: [Errno 13] Permission denied: '/Library/Python/2.7/site-packages/entrypoints.pyc'
Consider using the `--user` option or check the permissions.
";
        assert!(match_(&cmd("pip install -r requirements.txt", response1)));

        let response2 = "
Collecting bacon
  Downloading https://files.pythonhosted.org/packages/b2/81/19fb79139ee71c8bc4e5a444546f318e2b87253b8939ec8a7e10d63b7341/bacon-0.3.1.zip (11.0MB)
    100% |████████████████████████████████| 11.0MB 3.0MB/s
Installing collected packages: bacon
  Running setup.py install for bacon ... done
Successfully installed bacon-0.3.1
";
        assert!(!match_(&cmd("pip install bacon", response2)));
    }

    #[test]
    fn test_get_new_command() {
        assert_eq!(
            get_new_command(&cmd("pip install -r requirements.txt", "")),
            "pip install --user -r requirements.txt"
        );
        assert_eq!(get_new_command(&cmd("pip install bacon", "")), "pip install --user bacon");
        assert_eq!(
            get_new_command(&cmd("pip install --user -r requirements.txt", "")),
            "sudo pip install -r requirements.txt"
        );
    }
}
