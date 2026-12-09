use super::bash::{log_path, unquote};
use super::{
    Aliases, Shell, ShellConfiguration, VersionResult, create_shell_configuration, dict_from_pairs, read_stdout,
};
use crate::conf::settings;
use crate::consts::{ARGUMENT_PLACEHOLDER, USER_COMMAND_MARK};
use crate::os;
use crate::pystr;
use crate::utils::memoize;

pub struct Zsh;

fn parse_alias(alias: &str) -> (String, String) {
    let (name, value) = alias.split_once('=').expect("checked by caller");
    (name.to_string(), unquote(value))
}

pub(super) fn now_secs() -> u64 {
    std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0)
}

impl Shell for Zsh {
    fn key(&self) -> &'static str {
        "zsh"
    }

    fn friendly_name(&self) -> &'static str {
        "ZSH"
    }

    fn app_alias(&self, alias_name: &str) -> String {
        let alter_history =
            if settings().borrow().alter_history() { "test -n \"$TF_CMD\" && print -s $TF_CMD" } else { "" };
        format!(
            "
            {name} () {{
                TF_PYTHONIOENCODING=$PYTHONIOENCODING;
                export TF_SHELL=zsh;
                export TF_ALIAS={name};
                TF_SHELL_ALIASES=$(alias);
                export TF_SHELL_ALIASES;
                TF_HISTORY=\"$(fc -ln -10)\";
                export TF_HISTORY;
                export PYTHONIOENCODING=utf-8;
                TF_CMD=$(
                    thefuck {placeholder} $@
                ) && eval $TF_CMD;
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
            let mark = format!("%{{{}{}%}}", USER_COMMAND_MARK, "\u{8}".repeat(USER_COMMAND_MARK.chars().count()));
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
                rm -f {log};
                exit
            ",
                log = log_path()
            )
        }
    }

    fn get_aliases(&self) -> Aliases {
        memoize("zsh", "get_aliases", || {
            let raw = os::environ_get("TF_SHELL_ALIASES").unwrap_or_default();
            dict_from_pairs(raw.split('\n').filter(|a| !a.is_empty() && a.contains('=')).map(parse_alias))
        })
    }

    fn get_history_file_name(&self) -> String {
        os::environ_get("HISTFILE").unwrap_or_else(|| os::expanduser("~/.zsh_history"))
    }

    fn get_history_line(&self, command_script: &str) -> String {
        format!(": {}:0;{}\n", now_secs(), command_script)
    }

    fn script_from_history(&self, line: &str) -> String {
        match line.split_once(';') {
            Some((_, rest)) => rest.to_string(),
            None => String::new(),
        }
    }

    fn how_to_configure(&self) -> Option<ShellConfiguration> {
        Some(create_shell_configuration("eval $(thefuck --alias)", "~/.zshrc", "source ~/.zshrc"))
    }

    fn get_version(&self) -> VersionResult {
        Ok(pystr::strip(&read_stdout(&["zsh", "-c", "echo $ZSH_VERSION"])?).to_string())
    }
}
