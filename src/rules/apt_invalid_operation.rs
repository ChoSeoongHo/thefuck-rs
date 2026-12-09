//! Port of `thefuck/rules/apt_invalid_operation.py`.

use crate::prelude::*;
use crate::specific::apt_available;

fn match_(command: &Command) -> bool {
    sudo_support(command, |command| {
        for_app(command, &["apt", "apt-get", "apt-cache"], |command| command.output().contains("E: Invalid operation"))
    })
}

fn parse_apt_operations(help_text_lines: &[&[u8]]) -> Vec<String> {
    let mut is_commands_list = false;
    let mut operations = Vec::new();
    for line in help_text_lines {
        let line = pystr::decode_utf8(line);
        let line = pystr::strip(&line);
        if is_commands_list && !line.is_empty() {
            operations.push(pystr::split_ws(line)[0].to_string());
        } else if line.starts_with("Basic commands:") || line.starts_with("Most used commands:") {
            is_commands_list = true;
        }
    }
    operations
}

fn parse_apt_get_and_cache_operations(help_text_lines: &[&[u8]]) -> Vec<String> {
    let mut is_commands_list = false;
    let mut operations = Vec::new();
    for line in help_text_lines {
        let line = pystr::decode_utf8(line);
        let line = pystr::strip(&line);
        if is_commands_list {
            if line.is_empty() {
                return operations;
            }
            operations.push(pystr::split_ws(line)[0].to_string());
        } else if line.starts_with("Commands:") || line.starts_with("Most used commands:") {
            is_commands_list = true;
        }
    }
    operations
}

fn get_operations(app: &str) -> Vec<String> {
    let proc = os::run(&os::ProcSpec::new(&[app, "--help"]).stderr(os::Stdio::Pipe)).unwrap_or_else(|e| os::raise(e));
    // Lines are decoded while parsing: the original stops reading after the commands list.
    let lines: Vec<&[u8]> = proc.stdout.split_inclusive(|&b| b == b'\n').collect();

    if app == "apt" { parse_apt_operations(&lines) } else { parse_apt_get_and_cache_operations(&lines) }
}

fn get_new_command(command: &Command) -> NewCommand {
    sudo_support(command, |command| {
        let invalid_operation = *pystr::at(&pystr::split_ws(command.output()), -1);

        if invalid_operation == "uninstall" {
            NewCommand::Many(vec![command.script.replace("uninstall", "remove")])
        } else {
            let operations = get_operations(pystr::at(command.script_parts(), 0));
            replace_command(command, invalid_operation, &operations).into()
        }
    })
}

pub const RULE: RuleDef =
    RuleDef { enabled_by_default: apt_available, ..RuleDef::new("apt_invalid_operation", match_, get_new_command) };

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::*;

    fn invalid_operation(operation: &str) -> String {
        format!("E: Invalid operation {operation}")
    }

    const APT_HELP: &str = "apt 1.0.10.2ubuntu1 for amd64 compiled on Oct  5 2015 15:55:05
Usage: apt [options] command

CLI for apt.
Basic commands:
 list - list packages based on package names
 search - search in package descriptions
 show - show package details

 update - update list of available packages

 install - install packages
 remove  - remove packages

 upgrade - upgrade the system by installing/upgrading packages
 full-upgrade - upgrade the system by removing/installing/upgrading packages

 edit-sources - edit the source information file
";
    const APT_OPERATIONS: [&str; 9] =
        ["list", "search", "show", "update", "install", "remove", "upgrade", "full-upgrade", "edit-sources"];

    const APT_GET_HELP: &str = "apt 1.0.10.2ubuntu1 for amd64 compiled on Oct  5 2015 15:55:05
Usage: apt-get [options] command
       apt-get [options] install|remove pkg1 [pkg2 ...]
       apt-get [options] source pkg1 [pkg2 ...]

apt-get is a simple command line interface for downloading and
installing packages. The most frequently used commands are update
and install.

Commands:
   update - Retrieve new lists of packages
   upgrade - Perform an upgrade
   install - Install new packages (pkg is libc6 not libc6.deb)
   remove - Remove packages
   autoremove - Remove automatically all unused packages
   purge - Remove packages and config files
   source - Download source archives
   build-dep - Configure build-dependencies for source packages
   dist-upgrade - Distribution upgrade, see apt-get(8)
   dselect-upgrade - Follow dselect selections
   clean - Erase downloaded archive files
   autoclean - Erase old downloaded archive files
   check - Verify that there are no broken dependencies
   changelog - Download and display the changelog for the given package
   download - Download the binary package into the current directory

Options:
  -h  This help text.
  -q  Loggable output - no progress indicator
  -qq No output except for errors
  -d  Download only - do NOT install or unpack archives
  -s  No-act. Perform ordering simulation
  -y  Assume Yes to all queries and do not prompt
  -f  Attempt to correct a system with broken dependencies in place
  -m  Attempt to continue if archives are unlocatable
  -u  Show a list of upgraded packages as well
  -b  Build the source package after fetching it
  -V  Show verbose version numbers
  -c=? Read this configuration file
  -o=? Set an arbitrary configuration option, eg -o dir::cache=/tmp
See the apt-get(8), sources.list(5) and apt.conf(5) manual
pages for more information and options.
                       This APT has Super Cow Powers.
";
    const APT_GET_OPERATIONS: [&str; 15] = [
        "update",
        "upgrade",
        "install",
        "remove",
        "autoremove",
        "purge",
        "source",
        "build-dep",
        "dist-upgrade",
        "dselect-upgrade",
        "clean",
        "autoclean",
        "check",
        "changelog",
        "download",
    ];

    const NEW_APT_GET_HELP: &str = "apt 1.6.12 (amd64)
Usage: apt-get [options] command
       apt-get [options] install|remove pkg1 [pkg2 ...]
       apt-get [options] source pkg1 [pkg2 ...]

apt-get is a command line interface for retrieval of packages
and information about them from authenticated sources and
for installation, upgrade and removal of packages together
with their dependencies.

Most used commands:
  update - Retrieve new lists of packages
  upgrade - Perform an upgrade
  install - Install new packages (pkg is libc6 not libc6.deb)
  remove - Remove packages
  purge - Remove packages and config files
  autoremove - Remove automatically all unused packages
  dist-upgrade - Distribution upgrade, see apt-get(8)
  dselect-upgrade - Follow dselect selections
  build-dep - Configure build-dependencies for source packages
  clean - Erase downloaded archive files
  autoclean - Erase old downloaded archive files
  check - Verify that there are no broken dependencies
  source - Download source archives
  download - Download the binary package into the current directory
  changelog - Download and display the changelog for the given package

See apt-get(8) for more information about the available commands.
Configuration options and syntax is detailed in apt.conf(5).
Information about how to configure sources can be found in sources.list(5).
Package and version choices can be expressed via apt_preferences(5).
Security details are available in apt-secure(8).
                                        This APT has Super Cow Powers.
";
    const NEW_APT_GET_OPERATIONS: [&str; 15] = [
        "update",
        "upgrade",
        "install",
        "remove",
        "purge",
        "autoremove",
        "dist-upgrade",
        "dselect-upgrade",
        "build-dep",
        "clean",
        "autoclean",
        "check",
        "source",
        "download",
        "changelog",
    ];

    #[test]
    fn test_match() {
        for (script, output) in [
            ("apt", invalid_operation("saerch")),
            ("apt-get", invalid_operation("isntall")),
            ("apt-cache", invalid_operation("rumove")),
        ] {
            assert!(match_(&cmd(script, &output)), "{script}");
        }
    }

    #[test]
    fn test_not_match() {
        for (script, output) in [("vim", invalid_operation("vim")), ("apt-get", String::new())] {
            assert!(!match_(&cmd(script, &output)), "{script}");
        }
    }

    #[test]
    fn test_get_operations() {
        for (app, help_text, operations) in [
            ("apt", APT_HELP, &APT_OPERATIONS[..]),
            ("apt-get", APT_GET_HELP, &APT_GET_OPERATIONS[..]),
            ("apt-get", NEW_APT_GET_HELP, &NEW_APT_GET_OPERATIONS[..]),
        ] {
            mock_run_stdout(help_text);
            assert_eq!(get_operations(app), operations, "{app}");
        }
    }

    #[test]
    fn test_get_new_command() {
        for (script, output, help_text, result) in [
            ("apt-get isntall vim", invalid_operation("isntall"), APT_GET_HELP, "apt-get install vim"),
            ("apt saerch vim", invalid_operation("saerch"), APT_HELP, "apt search vim"),
            ("apt uninstall vim", invalid_operation("uninstall"), APT_HELP, "apt remove vim"),
        ] {
            mock_run_stdout(help_text);
            assert_eq!(get_new_command(&cmd(script, &output)).into_vec()[0], result, "{script}");
        }
    }

    #[test]
    fn test_get_new_command_sudo() {
        mock_run_stdout(APT_HELP);
        assert_eq!(
            get_new_command(&cmd("sudo apt saerch vim", &invalid_operation("saerch"))).into_vec()[0],
            "sudo apt search vim"
        );
    }
}
