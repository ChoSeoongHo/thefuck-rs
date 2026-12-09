//! Port of `thefuck/rules/cp_omitting_directory.py`.

use crate::prelude::*;

fn match_(command: &Command) -> bool {
    sudo_support(command, |command| {
        for_app(command, &["cp"], |command| {
            let output = command.output().to_lowercase();
            output.contains("omitting directory") || output.contains("is a directory")
        })
    })
}

fn get_new_command(command: &Command) -> NewCommand {
    sudo_support(command, |command| pyre::sub("^cp", "cp -a", &command.script).into())
}

pub const RULE: RuleDef = RuleDef::new("cp_omitting_directory", match_, get_new_command);

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::*;

    #[test]
    fn test_match() {
        for (script, output) in [("cp dir", "cp: dor: is a directory"), ("cp dir", "cp: omitting directory 'dir'")] {
            assert!(match_(&cmd(script, output)), "{script}");
        }
    }

    #[test]
    fn test_not_match() {
        for (script, output) in
            [("some dir", "cp: dor: is a directory"), ("some dir", "cp: omitting directory 'dir'"), ("cp dir", "")]
        {
            assert!(!match_(&cmd(script, output)), "{script}");
        }
    }

    #[test]
    fn test_get_new_command() {
        assert_eq!(get_new_command(&cmd("cp dir", "")), "cp -a dir");
    }

    #[test]
    fn sudo_is_kept() {
        assert_eq!(get_new_command(&cmd("sudo cp dir", "")), "sudo cp -a dir");
        assert!(match_(&cmd("sudo cp dir", "cp: omitting directory 'dir'")));
    }
}
