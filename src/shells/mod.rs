//! Shell specific actions (`thefuck/shells`). Each shell overrides the
//! `Generic` behaviour provided by the default trait methods.

mod bash;
mod fish;
mod generic;
mod powershell;
mod tcsh;
mod zsh;

use std::cell::RefCell;
use std::rc::Rc;

pub use bash::Bash;
pub use fish::Fish;
pub use generic::Generic;
pub use powershell::Powershell;
pub use tcsh::Tcsh;
pub use zsh::Zsh;

use crate::conf::settings;
use crate::logs;
use crate::os;
use crate::pystr;
use crate::utils::memoize;

/// `ShellConfiguration` namedtuple.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ShellConfiguration {
    pub content: String,
    pub path: String,
    pub reload: String,
    pub can_configure_automatically: bool,
}

/// Ordered `dict` of alias name to value.
pub type Aliases = Vec<(String, String)>;

/// Builds an alias dict from pairs with Python `dict(...)` semantics.
pub fn dict_from_pairs(pairs: impl IntoIterator<Item = (String, String)>) -> Aliases {
    let mut result: Aliases = Vec::new();
    for (k, v) in pairs {
        match result.iter_mut().find(|(name, _)| *name == k) {
            Some(entry) => entry.1 = v,
            None => result.push((k, v)),
        }
    }
    result
}

pub fn alias_get<'a>(aliases: &'a Aliases, name: &str) -> Option<&'a str> {
    aliases.iter().find(|(k, _)| k == name).map(|(_, v)| v.as_str())
}

/// Result of `_get_version`: `Err` carries the exception text.
pub type VersionResult = Result<String, String>;

pub const BUILTIN_COMMANDS: &[&str] = &[
    "alias", "bg", "bind", "break", "builtin", "case", "cd", "command", "compgen", "complete", "continue", "declare",
    "dirs", "disown", "echo", "enable", "eval", "exec", "exit", "export", "fc", "fg", "getopts", "hash", "help",
    "history", "if", "jobs", "kill", "let", "local", "logout", "popd", "printf", "pushd", "pwd", "read", "readonly",
    "return", "set", "shift", "shopt", "source", "suspend", "test", "times", "trap", "type", "typeset", "ulimit",
    "umask", "unalias", "unset", "until", "wait", "while",
];

pub trait Shell {
    /// Identifier used for memoization.
    fn key(&self) -> &'static str;

    fn friendly_name(&self) -> &'static str;

    fn get_aliases(&self) -> Aliases {
        Vec::new()
    }

    fn expand_aliases(&self, command_script: &str) -> String {
        let aliases = self.get_aliases();
        let binary = command_script.split(' ').next().unwrap_or("");
        match alias_get(&aliases, binary) {
            Some(value) => command_script.replacen(binary, value, 1),
            None => command_script.to_string(),
        }
    }

    /// Prepares command before running in app.
    #[allow(clippy::wrong_self_convention)]
    fn from_shell(&self, command_script: &str) -> String {
        self.expand_aliases(command_script)
    }

    /// Prepares command for running in shell.
    fn to_shell(&self, command_script: &str) -> String {
        command_script.to_string()
    }

    fn app_alias(&self, alias_name: &str) -> String {
        format!("alias {0}='eval \"$(TF_ALIAS={0} PYTHONIOENCODING=utf-8 thefuck \"$(fc -ln -1)\")\"'", alias_name)
    }

    fn instant_mode_alias(&self, alias_name: &str) -> String {
        logs::warn("Instant mode not supported by your shell");
        self.app_alias(alias_name)
    }

    fn get_history_file_name(&self) -> String {
        String::new()
    }

    fn get_history_line(&self, _command_script: &str) -> String {
        String::new()
    }

    fn get_history(&self) -> Vec<String> {
        memoize(self.key(), "get_history", || self.get_history_lines())
    }

    /// Returns list of history entries.
    fn get_history_lines(&self) -> Vec<String> {
        let name = self.get_history_file_name();
        if !os::is_file(&name) {
            return Vec::new();
        }
        let Ok(bytes) = os::read_bytes(&name) else {
            panic!("OSError: can't read history file {name}");
        };
        let text = pystr::decode_utf8_ignore(&bytes);
        let lines = pystr::readlines_universal(&text);
        let limit = settings().borrow().history_limit();
        let lines: &[String] = match limit {
            Some(n) => pystr::tail(&lines, -(n as isize)),
            None => &lines,
        };
        lines
            .iter()
            .map(|line| pystr::strip(&self.script_from_history(line)).to_string())
            .filter(|prepared| !prepared.is_empty())
            .collect()
    }

    fn and_(&self, commands: &[&str]) -> String {
        commands.join(" && ")
    }

    fn or_(&self, commands: &[&str]) -> String {
        commands.join(" || ")
    }

    fn how_to_configure(&self) -> Option<ShellConfiguration> {
        None
    }

    /// Split the command using shell-like syntax.
    fn split_command(&self, command: &str) -> Vec<String> {
        match crate::shlex::split(&command.replace("\\ ", "??")) {
            Ok(parts) => parts.into_iter().map(|s| s.replace("??", "\\ ")).collect(),
            Err(_) => command.split(' ').map(str::to_string).collect(),
        }
    }

    /// Return a shell-escaped version of the string.
    fn quote(&self, s: &str) -> String {
        crate::shlex::quote(s)
    }

    fn script_from_history(&self, line: &str) -> String {
        line.to_string()
    }

    /// Adds fixed command to shell history (only needed where the shell can't do it).
    fn put_to_history(&self, _command: &str) {}

    fn get_builtin_commands(&self) -> Vec<&'static str> {
        BUILTIN_COMMANDS.to_vec()
    }

    fn get_version(&self) -> VersionResult {
        Ok(String::new())
    }

    /// Returns the name and version of the current shell.
    fn info(&self) -> String {
        let version = match self.get_version() {
            Ok(v) => v,
            Err(e) => {
                logs::warn(&format!("Could not determine shell version: {e}"));
                String::new()
            }
        };
        pystr::rstrip(&format!("{} {}", self.friendly_name(), version)).to_string()
    }
}

/// `_create_shell_configuration`
pub fn create_shell_configuration(content: &str, path: &str, reload: &str) -> ShellConfiguration {
    ShellConfiguration {
        content: content.to_string(),
        path: path.to_string(),
        reload: reload.to_string(),
        can_configure_automatically: os::exists(&os::expanduser(path)),
    }
}

/// Runs a version probe like `Popen(args, stdout=PIPE, stderr=DEVNULL).stdout.read()`.
pub fn read_stdout(args: &[&str]) -> Result<String, String> {
    let spec = os::ProcSpec::new(args).stderr(os::Stdio::Null);
    match os::run(&spec) {
        Ok(out) => Ok(out.stdout_str()),
        Err(e) => Err(e.to_string()),
    }
}

pub fn by_name(name: &str) -> Option<Rc<dyn Shell>> {
    match name {
        "bash" => Some(Rc::new(Bash)),
        "fish" => Some(Rc::new(Fish)),
        "zsh" => Some(Rc::new(Zsh)),
        "csh" | "tcsh" => Some(Rc::new(Tcsh)),
        "powershell" | "pwsh" => Some(Rc::new(Powershell)),
        _ => None,
    }
}

fn get_shell_from_env() -> Option<Rc<dyn Shell>> {
    os::environ_get("TF_SHELL").and_then(|name| by_name(&name))
}

fn get_shell_from_proc() -> Rc<dyn Shell> {
    for (_, name) in os::process_ancestry(std::process::id()) {
        let stem = crate::pypath::splitext(&name).0;
        if let Some(shell) = by_name(&stem) {
            return shell;
        }
    }
    Rc::new(Generic)
}

thread_local! {
    static SHELL: RefCell<Option<Rc<dyn Shell>>> = RefCell::new(if cfg!(test) { Some(Rc::new(Generic)) } else { None });
}

/// The current shell (`thefuck.shells.shell`).
pub fn shell() -> Rc<dyn Shell> {
    if let Some(sh) = SHELL.with(|s| s.borrow().clone()) {
        return sh;
    }
    let detected = get_shell_from_env().unwrap_or_else(get_shell_from_proc);
    SHELL.with(|s| *s.borrow_mut() = Some(detected.clone()));
    detected
}

/// Replaces the current shell (tests' `set_shell`).
pub fn set_shell(shell: Rc<dyn Shell>) {
    SHELL.with(|s| *s.borrow_mut() = Some(shell));
}

#[cfg(test)]
mod tests;
