//! Test helpers mirroring the original `conftest.py` fixtures and mocks.
//!
//! Every Rust test runs in its own thread and all global state (settings,
//! shell, environment, OS hooks, captured output, memoization) is
//! thread-local, so tests are isolated like pytest's per-test fixtures.

use std::cell::Cell;
use std::io;
use std::path::PathBuf;
use std::rc::Rc;

pub use crate::conf::settings;
pub use crate::os::{ProcOutput, ProcSpec};
pub use crate::shells::{Aliases, Shell, ShellConfiguration};
pub use crate::types::{Command, CorrectedCommand, NewCommand, Rule, RuleDef, SideEffect};

use crate::consts::DEFAULT_PRIORITY;
use crate::os;

/// A temporary directory removed on drop.
pub struct TempDir {
    path: PathBuf,
}

thread_local! {
    static TEMP_COUNTER: Cell<u32> = const { Cell::new(0) };
}

impl TempDir {
    pub fn new() -> Self {
        let n = TEMP_COUNTER.with(|c| {
            c.set(c.get() + 1);
            c.get()
        });
        let thread = format!("{:?}", std::thread::current().id()).replace(|c: char| !c.is_ascii_alphanumeric(), "");
        let nanos =
            std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_nanos()).unwrap_or(0);
        let path = std::env::temp_dir().join(format!("thefuck-rs-test-{}-{thread}-{n}-{nanos}", std::process::id()));
        std::fs::create_dir_all(&path).expect("create temp dir");
        TempDir { path }
    }

    pub fn path(&self) -> String {
        self.path.to_string_lossy().into_owned()
    }

    pub fn join(&self, name: &str) -> String {
        self.path.join(name).to_string_lossy().into_owned()
    }
}

impl Default for TempDir {
    fn default() -> Self {
        TempDir::new()
    }
}

impl Drop for TempDir {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.path);
    }
}

/// `os_environ[key] = value`
pub fn set_env(key: &str, value: &str) {
    os::with_hooks(|h| {
        let env = h.env.get_or_insert_with(Vec::new);
        env.retain(|(k, _)| k != key);
        env.push((key.to_string(), value.to_string()));
    });
}

/// `del os_environ[key]`
pub fn unset_env(key: &str) {
    os::with_hooks(|h| {
        if let Some(env) = h.env.as_mut() {
            env.retain(|(k, _)| k != key);
        }
    });
}

/// `capsys.readouterr()`: returns and clears captured `(stdout, stderr)`.
pub fn capture() -> (String, String) {
    crate::output::capture_take()
}

/// The `no_colors` fixture.
pub fn no_colors() {
    settings().borrow_mut().set("no_colors", true);
}

/// `tests.utils.CorrectedCommand(script)`
pub fn corrected(script: &str) -> CorrectedCommand {
    CorrectedCommand::new(script, None, DEFAULT_PRIORITY)
}

/// `tests.utils.Rule(name)` with the test defaults.
pub fn rule(name: &str) -> Rule {
    Rule {
        name: name.to_string(),
        match_: Rc::new(|_| true),
        get_new_command: Rc::new(|_| NewCommand::One(String::new())),
        enabled_by_default: true,
        side_effect: None,
        priority: DEFAULT_PRIORITY,
        requires_output: true,
    }
}

/// `Command(script, output)`
pub fn cmd(script: &str, output: &str) -> Command {
    Command::new(script, output)
}

/// Replaces `which` (`shutil.which` / `thefuck.utils.which`).
pub fn mock_which(f: impl Fn(&str) -> Option<String> + 'static) {
    os::with_hooks(|h| h.which = Some(Rc::new(f)));
}

/// Replaces `subprocess.Popen(...)` runs.
pub fn mock_run(f: impl Fn(&ProcSpec) -> io::Result<ProcOutput> + 'static) {
    os::with_hooks(|h| h.run = Some(Rc::new(f)));
}

/// Every `Popen` call returns `stdout`.
pub fn mock_run_stdout(stdout: &str) {
    let stdout = stdout.to_string();
    mock_run(move |_| Ok(ProcOutput::with_stdout(stdout.as_bytes())));
}

/// Successive `Popen` calls return the given results (like `side_effect = [...]`).
pub fn mock_run_sequence(results: Vec<io::Result<ProcOutput>>) {
    let results = std::cell::RefCell::new(results.into_iter());
    mock_run(move |_| results.borrow_mut().next().unwrap_or_else(|| panic!("StopIteration")));
}

pub fn mock_is_file(f: impl Fn(&str) -> bool + 'static) {
    os::with_hooks(|h| h.is_file = Some(Rc::new(f)));
}

pub fn mock_is_dir(f: impl Fn(&str) -> bool + 'static) {
    os::with_hooks(|h| h.is_dir = Some(Rc::new(f)));
}

pub fn mock_exists(f: impl Fn(&str) -> bool + 'static) {
    os::with_hooks(|h| h.exists = Some(Rc::new(f)));
}

pub fn mock_access_x(f: impl Fn(&str) -> bool + 'static) {
    os::with_hooks(|h| h.access_x = Some(Rc::new(f)));
}

pub fn mock_listdir(f: impl Fn(&str) -> io::Result<Vec<String>> + 'static) {
    os::with_hooks(|h| h.listdir = Some(Rc::new(f)));
}

pub fn mock_cwd(path: &str) {
    os::with_hooks(|h| h.cwd = Some(path.to_string()));
}

/// The `set_shell` fixture.
pub fn set_shell<S: Shell + 'static>(shell: S) {
    crate::shells::set_shell(Rc::new(shell));
}

pub fn set_shell_rc(shell: Rc<dyn Shell>) {
    crate::shells::set_shell(shell);
}

/// Patches `thefuck.shells.shell.get_aliases` (on a generic shell).
pub fn mock_aliases(aliases: &[(&str, &str)]) {
    set_shell(MockShell::generic().aliases(aliases));
}

/// Patches `thefuck.shells.shell.get_history` (on a generic shell).
pub fn mock_history(history: &[&str]) {
    set_shell(MockShell::generic().history(history));
}

/// Patches `get_all_executables` for the current test.
pub fn mock_executables(executables: &[&str]) {
    crate::utils::mock_all_executables(Some(executables.iter().map(|s| s.to_string()).collect()));
}

/// Patches `get_valid_history_without_current` for the current test.
pub fn mock_valid_history(history: &[&str]) {
    crate::utils::mock_valid_history(Some(history.iter().map(|s| s.to_string()).collect()));
}

/// A shell whose methods can be patched; the rest is delegated to `inner`.
pub struct MockShell {
    inner: Rc<dyn Shell>,
    aliases: Option<Aliases>,
    history: Option<Vec<String>>,
    configuration: Option<Option<ShellConfiguration>>,
}

impl MockShell {
    pub fn wrapping(inner: Rc<dyn Shell>) -> Self {
        MockShell { inner, aliases: None, history: None, configuration: None }
    }

    pub fn generic() -> Self {
        MockShell::wrapping(Rc::new(crate::shells::Generic))
    }

    pub fn aliases(mut self, aliases: &[(&str, &str)]) -> Self {
        self.aliases = Some(aliases.iter().map(|(k, v)| (k.to_string(), v.to_string())).collect());
        self
    }

    pub fn history(mut self, history: &[&str]) -> Self {
        self.history = Some(history.iter().map(|s| s.to_string()).collect());
        self
    }

    pub fn how_to_configure(mut self, configuration: Option<ShellConfiguration>) -> Self {
        self.configuration = Some(configuration);
        self
    }
}

impl Shell for MockShell {
    fn key(&self) -> &'static str {
        self.inner.key()
    }
    fn friendly_name(&self) -> &'static str {
        self.inner.friendly_name()
    }
    fn get_aliases(&self) -> Aliases {
        self.aliases.clone().unwrap_or_else(|| self.inner.get_aliases())
    }
    fn expand_aliases(&self, command_script: &str) -> String {
        match &self.aliases {
            Some(aliases) => {
                let binary = command_script.split(' ').next().unwrap_or("");
                match crate::shells::alias_get(aliases, binary) {
                    Some(value) => command_script.replacen(binary, value, 1),
                    None => command_script.to_string(),
                }
            }
            None => self.inner.expand_aliases(command_script),
        }
    }
    fn from_shell(&self, command_script: &str) -> String {
        self.expand_aliases(command_script)
    }
    fn to_shell(&self, command_script: &str) -> String {
        self.inner.to_shell(command_script)
    }
    fn app_alias(&self, alias_name: &str) -> String {
        self.inner.app_alias(alias_name)
    }
    fn instant_mode_alias(&self, alias_name: &str) -> String {
        self.inner.instant_mode_alias(alias_name)
    }
    fn get_history_file_name(&self) -> String {
        self.inner.get_history_file_name()
    }
    fn get_history_line(&self, command_script: &str) -> String {
        self.inner.get_history_line(command_script)
    }
    fn get_history(&self) -> Vec<String> {
        self.history.clone().unwrap_or_else(|| self.inner.get_history())
    }
    fn get_history_lines(&self) -> Vec<String> {
        self.inner.get_history_lines()
    }
    fn and_(&self, commands: &[&str]) -> String {
        self.inner.and_(commands)
    }
    fn or_(&self, commands: &[&str]) -> String {
        self.inner.or_(commands)
    }
    fn how_to_configure(&self) -> Option<ShellConfiguration> {
        self.configuration.clone().unwrap_or_else(|| self.inner.how_to_configure())
    }
    fn split_command(&self, command: &str) -> Vec<String> {
        self.inner.split_command(command)
    }
    fn quote(&self, s: &str) -> String {
        self.inner.quote(s)
    }
    fn script_from_history(&self, line: &str) -> String {
        self.inner.script_from_history(line)
    }
    fn put_to_history(&self, command: &str) {
        self.inner.put_to_history(command)
    }
    fn get_builtin_commands(&self) -> Vec<&'static str> {
        self.inner.get_builtin_commands()
    }
    fn get_version(&self) -> crate::shells::VersionResult {
        self.inner.get_version()
    }
    fn info(&self) -> String {
        self.inner.info()
    }
}
