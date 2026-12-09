use super::zsh::now_secs;
use super::{
    Aliases, Shell, ShellConfiguration, VersionResult, create_shell_configuration, dict_from_pairs, read_stdout,
};
use crate::os;
use crate::pystr;
use crate::utils::memoize;

pub struct Tcsh;

impl Shell for Tcsh {
    fn key(&self) -> &'static str {
        "tcsh"
    }

    fn friendly_name(&self) -> &'static str {
        "Tcsh"
    }

    fn app_alias(&self, alias_name: &str) -> String {
        format!(
            "alias {0} 'setenv TF_SHELL tcsh && setenv TF_ALIAS {0} && set fucked_cmd=`history -h 2 | head -n 1` && eval `thefuck ${{fucked_cmd}}`'",
            alias_name
        )
    }

    fn get_aliases(&self) -> Aliases {
        memoize("tcsh", "get_aliases", || {
            let output = read_stdout(&["tcsh", "-ic", "alias"]).unwrap_or_else(|e| panic!("OSError: {e}"));
            dict_from_pairs(output.split('\n').filter(|a| !a.is_empty() && a.contains('\t')).map(|alias| {
                let (name, value) = alias.split_once('\t').expect("checked above");
                (name.to_string(), value.to_string())
            }))
        })
    }

    fn get_history_file_name(&self) -> String {
        os::environ_get("HISTFILE").unwrap_or_else(|| os::expanduser("~/.history"))
    }

    fn get_history_line(&self, command_script: &str) -> String {
        format!("#+{}\n{}\n", now_secs(), command_script)
    }

    fn how_to_configure(&self) -> Option<ShellConfiguration> {
        Some(create_shell_configuration("eval `thefuck --alias`", "~/.tcshrc", "tcsh"))
    }

    fn get_version(&self) -> VersionResult {
        let out = read_stdout(&["tcsh", "--version"])?;
        pystr::split_ws(&out).get(1).map(|s| s.to_string()).ok_or_else(|| "list index out of range".to_string())
    }
}
