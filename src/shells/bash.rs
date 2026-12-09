use super::{
    Aliases, Shell, ShellConfiguration, VersionResult, create_shell_configuration, dict_from_pairs, read_stdout,
};
use crate::conf::settings;
use crate::consts::{ARGUMENT_PLACEHOLDER, USER_COMMAND_MARK};
use crate::os;
use crate::pystr;
use crate::utils::memoize;

pub struct Bash;

/// `_parse_alias` for `alias name='value'` lines.
fn parse_alias(alias: &str) -> (String, String) {
    let stripped = alias.replacen("alias ", "", 1);
    let (name, value) = stripped.split_once('=').expect("checked by caller");
    (name.to_string(), unquote(value))
}

/// Removes matching surrounding quotes; panics like `IndexError` on an empty value.
pub(super) fn unquote(value: &str) -> String {
    let first = pystr::char_at(value, 0);
    let last = pystr::char_at(value, -1);
    if (first == last && first == '"') || (first == last && first == '\'') {
        pystr::slice(value, Some(1), Some(-1))
    } else {
        value.to_string()
    }
}

pub(super) fn log_path() -> String {
    use std::hash::{BuildHasher, Hasher};
    let mut hex = String::new();
    for i in 0..2u64 {
        let mut hasher = std::collections::hash_map::RandomState::new().build_hasher();
        hasher.write_u64(i);
        hasher.write_u128(
            std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_nanos()).unwrap_or(0),
        );
        hasher.write_u32(std::process::id());
        hex.push_str(&format!("{:016x}", hasher.finish()));
    }
    crate::pypath::join(&os::gettempdir(), &[&format!("thefuck-script-log-{hex}")])
}

impl Shell for Bash {
    fn key(&self) -> &'static str {
        "bash"
    }

    fn friendly_name(&self) -> &'static str {
        "Bash"
    }

    fn app_alias(&self, alias_name: &str) -> String {
        let alter_history = if settings().borrow().alter_history() { "history -s $TF_CMD;" } else { "" };
        format!(
            "
            function {name} () {{
                TF_PYTHONIOENCODING=$PYTHONIOENCODING;
                export TF_SHELL=bash;
                export TF_ALIAS={name};
                export TF_SHELL_ALIASES=$(alias);
                export TF_HISTORY=$(fc -ln -10);
                export PYTHONIOENCODING=utf-8;
                TF_CMD=$(
                    thefuck {placeholder} \"$@\"
                ) && eval \"$TF_CMD\";
                unset TF_HISTORY;
                export PYTHONIOENCODING=$TF_PYTHONIOENCODING;
                {alter_history}
            }}
        ",
            name = alias_name,
            placeholder = ARGUMENT_PLACEHOLDER,
            alter_history = alter_history
        )
    }

    fn instant_mode_alias(&self, alias_name: &str) -> String {
        if os::environ_get("THEFUCK_INSTANT_MODE").unwrap_or_default().to_lowercase() == "true" {
            let mark = format!("{}{}", USER_COMMAND_MARK, "\u{8}".repeat(USER_COMMAND_MARK.chars().count()));
            format!(
                "
                export PS1=\"{mark}$PS1\";
                {app_alias}
            ",
                app_alias = self.app_alias(alias_name)
            )
        } else {
            format!(
                "
                export THEFUCK_INSTANT_MODE=True;
                export THEFUCK_OUTPUT_LOG={log};
                thefuck --shell-logger {log};
                rm {log};
                exit
            ",
                log = log_path()
            )
        }
    }

    fn get_aliases(&self) -> Aliases {
        memoize("bash", "get_aliases", || {
            let raw = os::environ_get("TF_SHELL_ALIASES").unwrap_or_default();
            dict_from_pairs(raw.split('\n').filter(|a| !a.is_empty() && a.contains('=')).map(parse_alias))
        })
    }

    fn get_history_file_name(&self) -> String {
        os::environ_get("HISTFILE").unwrap_or_else(|| os::expanduser("~/.bash_history"))
    }

    fn get_history_line(&self, command_script: &str) -> String {
        format!("{command_script}\n")
    }

    fn how_to_configure(&self) -> Option<ShellConfiguration> {
        // The original checks a non-empty path join, which is always true.
        let config = "~/.bashrc";
        Some(create_shell_configuration("eval \"$(thefuck --alias)\"", config, &format!("source {config}")))
    }

    fn get_version(&self) -> VersionResult {
        Ok(pystr::strip(&read_stdout(&["bash", "-c", "echo $BASH_VERSION"])?).to_string())
    }
}
