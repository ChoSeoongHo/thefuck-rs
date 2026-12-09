//! Port of `thefuck/rules/apt_list_upgradable.py`.

use crate::prelude::*;
use crate::specific::apt_available;

fn match_(command: &Command) -> bool {
    sudo_support(command, |command| {
        for_app(command, &["apt"], |command| command.output().contains("apt list --upgradable"))
    })
}

fn get_new_command(command: &Command) -> NewCommand {
    sudo_support(command, |_| NewCommand::from("apt list --upgradable"))
}

pub const RULE: RuleDef =
    RuleDef { enabled_by_default: apt_available, ..RuleDef::new("apt_list_upgradable", match_, get_new_command) };

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::*;

    const FULL_ENGLISH_OUTPUT: &str = "
Hit:1 http://us.archive.ubuntu.com/ubuntu zesty InRelease
Hit:2 http://us.archive.ubuntu.com/ubuntu zesty-updates InRelease
Get:3 http://us.archive.ubuntu.com/ubuntu zesty-backports InRelease [89.2 kB]
Hit:4 http://security.ubuntu.com/ubuntu zesty-security InRelease
Hit:5 http://ppa.launchpad.net/ubuntu-mozilla-daily/ppa/ubuntu zesty InRelease
Hit:6 https://download.docker.com/linux/ubuntu zesty InRelease
Hit:7 https://cli-assets.heroku.com/branches/stable/apt ./ InRelease
Fetched 89.2 kB in 0s (122 kB/s)
Reading package lists... Done
Building dependency tree
Reading state information... Done
8 packages can be upgraded. Run 'apt list --upgradable' to see them.
";

    const MATCH_OUTPUT: [&str; 2] = [
        FULL_ENGLISH_OUTPUT,
        "Führen Sie »apt list --upgradable« aus, um sie anzuzeigen.", // German
    ];

    const NO_MATCH_OUTPUT: &str = "
Hit:1 http://us.archive.ubuntu.com/ubuntu zesty InRelease
Get:2 http://us.archive.ubuntu.com/ubuntu zesty-updates InRelease [89.2 kB]
Get:3 http://us.archive.ubuntu.com/ubuntu zesty-backports InRelease [89.2 kB]
Get:4 http://security.ubuntu.com/ubuntu zesty-security InRelease [89.2 kB]
Hit:5 https://cli-assets.heroku.com/branches/stable/apt ./ InRelease
Hit:6 http://ppa.launchpad.net/ubuntu-mozilla-daily/ppa/ubuntu zesty InRelease
Hit:7 https://download.docker.com/linux/ubuntu zesty InRelease
Get:8 http://us.archive.ubuntu.com/ubuntu zesty-updates/main i386 Packages [232 kB]
Get:9 http://us.archive.ubuntu.com/ubuntu zesty-updates/main amd64 Packages [235 kB]
Get:10 http://us.archive.ubuntu.com/ubuntu zesty-updates/main amd64 DEP-11 Metadata [55.2 kB]
Get:11 http://us.archive.ubuntu.com/ubuntu zesty-updates/main DEP-11 64x64 Icons [32.3 kB]
Get:12 http://us.archive.ubuntu.com/ubuntu zesty-updates/universe amd64 Packages [156 kB]
Get:13 http://us.archive.ubuntu.com/ubuntu zesty-updates/universe i386 Packages [156 kB]
Get:14 http://us.archive.ubuntu.com/ubuntu zesty-updates/universe amd64 DEP-11 Metadata [175 kB]
Get:15 http://us.archive.ubuntu.com/ubuntu zesty-updates/universe DEP-11 64x64 Icons [253 kB]
Get:16 http://us.archive.ubuntu.com/ubuntu zesty-updates/multiverse amd64 DEP-11 Metadata [5,840 B]
Get:17 http://us.archive.ubuntu.com/ubuntu zesty-backports/universe amd64 DEP-11 Metadata [4,588 B]
Get:18 http://security.ubuntu.com/ubuntu zesty-security/main amd64 DEP-11 Metadata [12.7 kB]
Get:19 http://security.ubuntu.com/ubuntu zesty-security/main DEP-11 64x64 Icons [17.6 kB]
Get:20 http://security.ubuntu.com/ubuntu zesty-security/universe amd64 DEP-11 Metadata [21.6 kB]
Get:21 http://security.ubuntu.com/ubuntu zesty-security/universe DEP-11 64x64 Icons [47.7 kB]
Get:22 http://security.ubuntu.com/ubuntu zesty-security/multiverse amd64 DEP-11 Metadata [208 B]
Fetched 1,673 kB in 0s (1,716 kB/s)
Reading package lists... Done
Building dependency tree
Reading state information... Done
All packages are up to date.
";

    #[test]
    fn test_match() {
        for output in MATCH_OUTPUT {
            assert!(match_(&cmd("sudo apt update", output)));
        }
    }

    #[test]
    fn test_not_match() {
        for command in [
            cmd("apt-cache search foo", ""),
            cmd("aptitude search foo", ""),
            cmd("apt search foo", ""),
            cmd("apt-get install foo", ""),
            cmd("apt-get source foo", ""),
            cmd("apt-get clean", ""),
            cmd("apt-get remove", ""),
            cmd("apt-get update", ""),
            cmd("sudo apt update", NO_MATCH_OUTPUT),
        ] {
            assert!(!match_(&command), "{}", command.script);
        }
    }

    #[test]
    fn test_get_new_command() {
        for output in MATCH_OUTPUT {
            assert_eq!(get_new_command(&cmd("sudo apt update", output)), "sudo apt list --upgradable");
            assert_eq!(get_new_command(&cmd("apt update", output)), "apt list --upgradable");
        }
    }

    #[test]
    fn enabled_only_with_apt() {
        mock_which(|name| (name == "apt-get").then(|| "/usr/bin/apt-get".to_string()));
        assert!((RULE.enabled_by_default)());
        mock_which(|_| None);
        assert!(!(RULE.enabled_by_default)());
    }
}
