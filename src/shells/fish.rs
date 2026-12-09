use super::{
    Aliases, Shell, ShellConfiguration, VersionResult, create_shell_configuration, dict_from_pairs, read_stdout,
};
use crate::conf::settings;
use crate::consts::ARGUMENT_PLACEHOLDER;
use crate::exc::Exception;
use crate::logs;
use crate::os;
use crate::pystr;
use crate::utils::cache;

pub struct Fish;

fn get_functions(overridden: &[String]) -> Aliases {
    let key = format!("fish._get_functions:{overridden:?}");
    cache(&["~/.config/fish/config.fish", "~/.config/fish/functions"], &key, || {
        let out = read_stdout(&["fish", "-ic", "functions"]).unwrap_or_else(|e| panic!("OSError: {e}"));
        dict_from_pairs(
            pystr::strip(&out)
                .split('\n')
                .filter(|f| !overridden.iter().any(|o| o == f))
                .map(|f| (f.to_string(), f.to_string())),
        )
    })
}

fn get_raw_aliases(overridden: &[String]) -> Aliases {
    let key = format!("fish._get_aliases:{overridden:?}");
    cache(&["~/.config/fish/config.fish"], &key, || {
        let out = read_stdout(&["fish", "-ic", "alias"]).unwrap_or_else(|e| panic!("OSError: {e}"));
        let alias_out = pystr::strip(&out);
        if alias_out.is_empty() {
            return Vec::new();
        }
        let mut aliases = Vec::new();
        for alias in alias_out.split('\n') {
            let stripped = alias.replacen("alias ", "", 1);
            let Some((name, value)) = [' ', '='].iter().find_map(|sep| stripped.split_once(*sep)) else {
                continue;
            };
            if !overridden.iter().any(|o| o == name) {
                aliases.push((name.to_string(), value.to_string()));
            }
        }
        dict_from_pairs(aliases)
    })
}

impl Fish {
    pub fn get_overridden_aliases(&self) -> Vec<String> {
        let overridden = os::environ_get("THEFUCK_OVERRIDDEN_ALIASES")
            .or_else(|| os::environ_get("TF_OVERRIDDEN_ALIASES"))
            .unwrap_or_default();
        let mut default: Vec<String> = ["cd", "grep", "ls", "man", "open"].iter().map(|s| s.to_string()).collect();
        for alias in overridden.split(',') {
            let alias = pystr::strip(alias).to_string();
            if !default.contains(&alias) {
                default.push(alias);
            }
        }
        default.sort();
        default
    }

    fn put_to_history_inner(&self, command_script: &str) -> std::io::Result<()> {
        let history_file_name = self.get_history_file_name();
        if os::is_file(&history_file_name) {
            os::append_string(&history_file_name, &self.get_history_line(command_script))?;
        }
        Ok(())
    }
}

impl Shell for Fish {
    fn key(&self) -> &'static str {
        "fish"
    }

    fn friendly_name(&self) -> &'static str {
        "Fish Shell"
    }

    fn app_alias(&self, alias_name: &str) -> String {
        let alter_history = if settings().borrow().alter_history() {
            "    builtin history delete --exact --case-sensitive -- $fucked_up_command\n    builtin history merge\n"
        } else {
            ""
        };
        format!(
            "function {0} -d \"Correct your previous console command\"\n  set -l fucked_up_command $history[1]\n  env TF_SHELL=fish TF_ALIAS={0} PYTHONIOENCODING=utf-8 thefuck $fucked_up_command {2} $argv | read -l unfucked_command\n  if [ \"$unfucked_command\" != \"\" ]\n    eval $unfucked_command\n{1}  end\nend",
            alias_name, alter_history, ARGUMENT_PLACEHOLDER
        )
    }

    fn get_aliases(&self) -> Aliases {
        let overridden = self.get_overridden_aliases();
        let mut functions = get_functions(&overridden);
        for (name, value) in get_raw_aliases(&overridden) {
            match functions.iter_mut().find(|(k, _)| *k == name) {
                Some(entry) => entry.1 = value,
                None => functions.push((name, value)),
            }
        }
        functions
    }

    fn expand_aliases(&self, command_script: &str) -> String {
        let aliases = self.get_aliases();
        let binary = command_script.split(' ').next().unwrap_or("");
        match super::alias_get(&aliases, binary) {
            Some(value) if value != binary => command_script.replacen(binary, value, 1),
            Some(_) => format!("fish -ic \"{}\"", command_script.replace('"', "\\\"")),
            None => command_script.to_string(),
        }
    }

    fn get_history_file_name(&self) -> String {
        os::expanduser("~/.config/fish/fish_history")
    }

    fn get_history_line(&self, command_script: &str) -> String {
        format!("- cmd: {}\n   when: {}\n", command_script, super::zsh::now_secs())
    }

    fn script_from_history(&self, line: &str) -> String {
        match line.split_once("- cmd: ") {
            Some((_, rest)) => rest.to_string(),
            None => String::new(),
        }
    }

    fn and_(&self, commands: &[&str]) -> String {
        commands.join("; and ")
    }

    fn or_(&self, commands: &[&str]) -> String {
        commands.join("; or ")
    }

    fn how_to_configure(&self) -> Option<ShellConfiguration> {
        Some(create_shell_configuration("thefuck --alias | source", "~/.config/fish/config.fish", "fish"))
    }

    fn get_version(&self) -> VersionResult {
        let out = read_stdout(&["fish", "--version"])?;
        pystr::split_ws(&out).last().map(|s| s.to_string()).ok_or_else(|| "list index out of range".to_string())
    }

    fn put_to_history(&self, command: &str) {
        if let Err(e) = self.put_to_history_inner(command) {
            logs::exception("Can't update history", &Exception::new(format!("OSError: {e}")));
        }
    }
}
