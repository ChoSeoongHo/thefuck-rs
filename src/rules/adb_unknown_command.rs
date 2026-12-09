//! Port of `thefuck/rules/adb_unknown_command.py`.

use crate::prelude::*;

const ADB_COMMANDS: [&str; 35] = [
    "backup",
    "bugreport",
    "connect",
    "devices",
    "disable-verity",
    "disconnect",
    "enable-verity",
    "emu",
    "forward",
    "get-devpath",
    "get-serialno",
    "get-state",
    "install",
    "install-multiple",
    "jdwp",
    "keygen",
    "kill-server",
    "logcat",
    "pull",
    "push",
    "reboot",
    "reconnect",
    "restore",
    "reverse",
    "root",
    "run-as",
    "shell",
    "sideload",
    "start-server",
    "sync",
    "tcpip",
    "uninstall",
    "unroot",
    "usb",
    "wait-for",
];

fn match_(command: &Command) -> bool {
    is_app(command, &["adb"], 0) && command.output().starts_with("Android Debug Bridge version")
}

fn get_new_command(command: &Command) -> NewCommand {
    let parts = command.script_parts();
    for (idx, arg) in parts.iter().enumerate().skip(1) {
        // Allowed params to ADB are a/d/e/s/H/P/L where s, H, P and L take additional args,
        // for example `adb -s 111 logcat` or `adb -e logcat`.
        if pystr::char_at(arg, 0) != '-' && !["-s", "-H", "-P", "-L"].contains(&parts[idx - 1].as_str()) {
            let adb_cmd = get_closest(arg, &ADB_COMMANDS);
            return replace_argument(&command.script, arg, &adb_cmd).into();
        }
    }
    NewCommand::PyNone
}

pub const RULE: RuleDef = RuleDef::new("adb_unknown_command", match_, get_new_command);

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::*;

    const OUTPUT: &str = "Android Debug Bridge version 1.0.31

 -d                            - directs command to the only connected USB device
                                 returns an error if more than one USB device is present.
 -e                            - directs command to the only running emulator.
                                 returns an error if more than one emulator is running.
 -s <specific device>          - directs command to the device or emulator with the given
                                 serial number or qualifier. Overrides ANDROID_SERIAL
                                 environment variable.
";

    #[test]
    fn test_match() {
        for script in ["adb lgcat", "adb puhs"] {
            assert!(match_(&cmd(script, OUTPUT)), "{script}");
        }
    }

    #[test]
    fn test_not_match() {
        for script in ["git branch foo", "abd push"] {
            assert!(!match_(&cmd(script, "")), "{script}");
        }
    }

    #[test]
    fn test_get_new_command() {
        for (script, new_command) in [
            ("adb puhs test.bin /sdcard/test.bin", "adb push test.bin /sdcard/test.bin"),
            ("adb -s 1111 logcta", "adb -s 1111 logcat"),
            ("adb -P 666 pulll /sdcard/test.bin", "adb -P 666 pull /sdcard/test.bin"),
            ("adb -d logcatt", "adb -d logcat"),
            ("adb -e reboott", "adb -e reboot"),
        ] {
            assert_eq!(get_new_command(&cmd(script, OUTPUT)), new_command, "{script}");
        }
    }

    #[test]
    fn get_new_command_returns_none_without_a_subcommand() {
        for script in ["adb", "adb -s 1111"] {
            assert_eq!(get_new_command(&cmd(script, OUTPUT)), NewCommand::PyNone, "{script}");
        }
    }
}
