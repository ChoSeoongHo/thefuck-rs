//! Port of `thefuck/rules/apt_upgrade.py`.

use crate::prelude::*;
use crate::specific::apt_available;

fn match_(command: &Command) -> bool {
    sudo_support(command, |command| {
        for_app(command, &["apt"], |command| {
            command.script == "apt list --upgradable" && pystr::strip(command.output()).split('\n').count() > 1
        })
    })
}

fn get_new_command(command: &Command) -> NewCommand {
    sudo_support(command, |_| NewCommand::from("apt upgrade"))
}

pub const RULE: RuleDef =
    RuleDef { enabled_by_default: apt_available, ..RuleDef::new("apt_upgrade", match_, get_new_command) };

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::*;

    const MATCH_OUTPUT: &str = "
Listing... Done
heroku/stable 6.15.2-1 amd64 [upgradable from: 6.14.43-1]
resolvconf/zesty-updates,zesty-updates 1.79ubuntu4.1 all [upgradable from: 1.79ubuntu4]
squashfs-tools/zesty-updates 1:4.3-3ubuntu2.17.04.1 amd64 [upgradable from: 1:4.3-3ubuntu2]
unattended-upgrades/zesty-updates,zesty-updates 0.93.1ubuntu2.4 all [upgradable from: 0.93.1ubuntu2.3]
";

    const NO_MATCH_OUTPUT: &str = "
Listing... Done
";

    #[test]
    fn test_match() {
        assert!(match_(&cmd("apt list --upgradable", MATCH_OUTPUT)));
        assert!(match_(&cmd("sudo apt list --upgradable", MATCH_OUTPUT)));
    }

    #[test]
    fn test_not_match() {
        for command in
            [cmd("apt list --upgradable", NO_MATCH_OUTPUT), cmd("sudo apt list --upgradable", NO_MATCH_OUTPUT)]
        {
            assert!(!match_(&command), "{}", command.script);
        }
    }

    #[test]
    fn test_get_new_command() {
        assert_eq!(get_new_command(&cmd("apt list --upgradable", MATCH_OUTPUT)), "apt upgrade");
        assert_eq!(get_new_command(&cmd("sudo apt list --upgradable", MATCH_OUTPUT)), "sudo apt upgrade");
    }

    #[test]
    fn enabled_only_with_apt() {
        mock_which(|name| (name == "apt-get").then(|| "/usr/bin/apt-get".to_string()));
        assert!((RULE.enabled_by_default)());
        mock_which(|_| None);
        assert!(!(RULE.enabled_by_default)());
    }
}
