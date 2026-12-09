//! Port of `thefuck/rules/react_native_command_unrecognized.py`.

use crate::prelude::*;

fn match_(command: &Command) -> bool {
    for_app(command, &["react-native"], |command| {
        !pyre::findall(r"Unrecognized command '.*'", command.output()).is_empty()
    })
}

fn get_commands() -> Vec<String> {
    cache(&["package.json"], "react_native_command_unrecognized._get_commands", || {
        let proc = os::run(&os::ProcSpec::new(&["react-native", "--help"])).unwrap_or_else(|e| os::raise(e));
        let mut should_yield = false;
        let mut commands = Vec::new();
        for line in proc.stdout_lines() {
            let line = pystr::strip(&line);
            if line.is_empty() {
                continue;
            }
            if line.contains("Commands:") {
                should_yield = true;
                continue;
            }
            if should_yield {
                commands.push(line.split(' ').next().unwrap_or("").to_string());
            }
        }
        commands
    })
}

fn get_new_command(command: &Command) -> NewCommand {
    let found = pyre::findall(r"Unrecognized command '(.*)'", command.output());
    let misspelled_command = pystr::at(&found, 0);
    let commands = get_commands();
    replace_command(command, misspelled_command, &commands).into()
}

pub const RULE: RuleDef = RuleDef::new("react_native_command_unrecognized", match_, get_new_command);

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::*;

    fn output(command: &str) -> String {
        format!("Unrecognized command '{command}'")
    }

    const STDOUT: &str = "
Scanning 615 folders for symlinks in /home/nvbn/work/zcho/BookkaWebView/node_modules (6ms)

  Usage: react-native [options] [command]


  Options:

    -V, --version  output the version number
    -h, --help     output usage information


  Commands:

    start [options]                    starts the webserver
    run-ios [options]                  builds your app and starts it on iOS simulator
    run-android [options]              builds your app and starts it on a connected Android emulator or device
    new-library [options]              generates a native library bridge
    bundle [options]                   builds the javascript bundle for offline use
    unbundle [options]                 builds javascript as \"unbundle\" for offline use
    eject [options]                    Re-create the iOS and Android folders and native code
    link [options] [packageName]       links all native dependencies (updates native build files)
    unlink [options] <packageName>     unlink native dependency
    install [options] <packageName>    install and link native dependencies
    uninstall [options] <packageName>  uninstall and unlink native dependencies
    upgrade [options]                  upgrade your app's template files to the latest version; run this after updating the react-native version in your package.json and running npm install
    log-android [options]              starts adb logcat
    log-ios [options]                  starts iOS device syslog tail
";

    #[test]
    fn test_match() {
        for (script, out) in
            [("react-native star", output("star")), ("react-native android-logs", output("android-logs"))]
        {
            assert!(match_(&cmd(script, &out)), "{script}");
        }
    }

    #[test]
    fn test_not_match() {
        assert!(!match_(&cmd("gradle star", &output("star"))));
        assert!(!match_(&cmd("react-native start", "")));
    }

    #[test]
    fn test_get_new_command() {
        for (script, out, result) in [
            ("react-native star", output("star"), "react-native start"),
            ("react-native logsandroid -f", output("logsandroid"), "react-native log-android -f"),
        ] {
            mock_run_stdout(STDOUT);
            assert_eq!(get_new_command(&cmd(script, &out)).into_vec()[0], result, "{script}");
        }
    }
}
