//! Port of `thefuck/types.py`.

use std::cell::OnceCell;
use std::fmt;
use std::hash::{Hash, Hasher};
use std::rc::Rc;

use crate::conf::settings;
use crate::consts::DEFAULT_PRIORITY;
use crate::exc;
use crate::logs;
use crate::output;
use crate::shells::shell;
use crate::utils::{format_raw_script, get_alias};

/// Command that should be fixed.
#[derive(Clone)]
pub struct Command {
    pub script: String,
    /// `None` when the output could not be obtained (timeout, instant mode failure).
    pub output: Option<String>,
    parts: OnceCell<Vec<String>>,
}

impl Command {
    pub fn new(script: impl Into<String>, output: impl Into<String>) -> Self {
        Command { script: script.into(), output: Some(output.into()), parts: OnceCell::new() }
    }

    pub fn with_output(script: impl Into<String>, output: Option<String>) -> Self {
        Command { script: script.into(), output, parts: OnceCell::new() }
    }

    /// `command.output` for code that uses it as a string; panics like Python's
    /// `TypeError` when the output is `None`.
    pub fn output(&self) -> &str {
        self.output.as_deref().unwrap_or_else(|| panic!("TypeError: argument of type 'NoneType' is not iterable"))
    }

    /// `command.script_parts`
    pub fn script_parts(&self) -> &[String] {
        self.parts.get_or_init(|| match exc::catch(|| shell().split_command(&self.script)) {
            Ok(parts) => parts,
            Err(e) => {
                logs::debug(&format!("Can't split command script {} because:\n {}", self, e.message));
                Vec::new()
            }
        })
    }

    /// `command.update(script=...)`
    pub fn update_script(&self, script: impl Into<String>) -> Command {
        Command::with_output(script, self.output.clone())
    }

    /// `command.update(output=...)`
    pub fn update_output(&self, output: Option<String>) -> Command {
        Command::with_output(self.script.clone(), output)
    }

    /// `Command.from_raw_script(raw_script)`; `None` for `EmptyCommand`.
    pub fn from_raw_script(raw_script: &[String]) -> Option<Command> {
        let script = format_raw_script(raw_script);
        if script.is_empty() {
            return None;
        }
        let expanded = shell().from_shell(&script);
        let output = crate::output_readers::get_output(&script, &expanded);
        Some(Command::with_output(expanded, output))
    }
}

impl PartialEq for Command {
    fn eq(&self, other: &Self) -> bool {
        self.script == other.script && self.output == other.output
    }
}

impl fmt::Display for Command {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "Command(script={}, output={})", self.script, self.output.as_deref().unwrap_or("None"))
    }
}

impl fmt::Debug for Command {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "Command(script={:?}, output={:?})", self.script, self.output)
    }
}

/// Result of `get_new_command`: Python rules return either a string or a list.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum NewCommand {
    One(String),
    Many(Vec<String>),
    /// A rule that returned `None`: it becomes a correction shown as `None`
    /// that raises `TypeError` when it is run.
    PyNone,
}

impl NewCommand {
    /// The scripts of the corrections; `PyNone` gives no script.
    pub fn into_vec(self) -> Vec<String> {
        match self {
            NewCommand::One(s) => vec![s],
            NewCommand::Many(v) => v,
            NewCommand::PyNone => Vec::new(),
        }
    }

    pub fn map(self, f: impl Fn(String) -> String) -> NewCommand {
        match self {
            NewCommand::One(s) => NewCommand::One(f(s)),
            NewCommand::Many(v) => NewCommand::Many(v.into_iter().map(f).collect()),
            NewCommand::PyNone => NewCommand::PyNone,
        }
    }
}

impl From<String> for NewCommand {
    fn from(s: String) -> Self {
        NewCommand::One(s)
    }
}

impl From<&str> for NewCommand {
    fn from(s: &str) -> Self {
        NewCommand::One(s.to_string())
    }
}

impl From<&String> for NewCommand {
    fn from(s: &String) -> Self {
        NewCommand::One(s.clone())
    }
}

impl From<Vec<String>> for NewCommand {
    fn from(v: Vec<String>) -> Self {
        NewCommand::Many(v)
    }
}

impl From<Vec<&str>> for NewCommand {
    fn from(v: Vec<&str>) -> Self {
        NewCommand::Many(v.into_iter().map(str::to_string).collect())
    }
}

impl PartialEq<&str> for NewCommand {
    fn eq(&self, other: &&str) -> bool {
        matches!(self, NewCommand::One(s) if s == other)
    }
}

impl PartialEq<String> for NewCommand {
    fn eq(&self, other: &String) -> bool {
        matches!(self, NewCommand::One(s) if s == other)
    }
}

impl PartialEq<Vec<&str>> for NewCommand {
    fn eq(&self, other: &Vec<&str>) -> bool {
        matches!(self, NewCommand::Many(v) if v == other)
    }
}

impl PartialEq<Vec<String>> for NewCommand {
    fn eq(&self, other: &Vec<String>) -> bool {
        matches!(self, NewCommand::Many(v) if v == other)
    }
}

impl<const N: usize> PartialEq<[&str; N]> for NewCommand {
    fn eq(&self, other: &[&str; N]) -> bool {
        matches!(self, NewCommand::Many(v) if v == other)
    }
}

fn always_enabled() -> bool {
    true
}

/// Static description of a bundled rule (the module-level attributes of a rule file).
#[derive(Clone, Copy)]
pub struct RuleDef {
    pub name: &'static str,
    pub match_: fn(&Command) -> bool,
    pub get_new_command: fn(&Command) -> NewCommand,
    /// Evaluated when the rule is loaded, like module-level code in the original.
    pub enabled_by_default: fn() -> bool,
    pub side_effect: Option<fn(&Command, &str)>,
    pub priority: i64,
    pub requires_output: bool,
}

impl RuleDef {
    pub const fn new(
        name: &'static str,
        match_: fn(&Command) -> bool,
        get_new_command: fn(&Command) -> NewCommand,
    ) -> Self {
        RuleDef {
            name,
            match_,
            get_new_command,
            enabled_by_default: always_enabled,
            side_effect: None,
            priority: DEFAULT_PRIORITY,
            requires_output: true,
        }
    }

    /// File name used for ordering, like `sorted(path.glob('*.py'))`.
    pub fn file_name(&self) -> String {
        format!("{}.py", self.name)
    }
}

/// A side effect with function identity (compared like Python function objects).
#[derive(Clone)]
pub struct SideEffect {
    pub name: String,
    pub func: SideEffectFn,
}

pub type SideEffectFn = Rc<dyn Fn(&Command, &str)>;

impl SideEffect {
    pub fn new(name: impl Into<String>, func: impl Fn(&Command, &str) + 'static) -> Self {
        SideEffect { name: name.into(), func: Rc::new(func) }
    }

    fn addr(&self) -> usize {
        Rc::as_ptr(&self.func) as *const () as usize
    }
}

impl PartialEq for SideEffect {
    fn eq(&self, other: &Self) -> bool {
        self.addr() == other.addr()
    }
}

impl Eq for SideEffect {}

impl fmt::Debug for SideEffect {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "<function {}.side_effect>", self.name)
    }
}

pub type MatchFn = Rc<dyn Fn(&Command) -> bool>;
pub type GetNewCommandFn = Rc<dyn Fn(&Command) -> NewCommand>;

/// Rule for fixing commands.
#[derive(Clone)]
pub struct Rule {
    pub name: String,
    pub match_: MatchFn,
    pub get_new_command: GetNewCommandFn,
    pub enabled_by_default: bool,
    pub side_effect: Option<SideEffect>,
    pub priority: i64,
    pub requires_output: bool,
}

impl fmt::Debug for Rule {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "Rule(name={}, enabled_by_default={}, side_effect={:?}, priority={}, requires_output={})",
            self.name, self.enabled_by_default, self.side_effect, self.priority, self.requires_output
        )
    }
}

impl Rule {
    /// `Rule.from_path`: `None` when the rule is excluded or fails to load.
    pub fn from_def(def: &RuleDef) -> Option<Rule> {
        let name = def.name;
        if settings().borrow().exclude_rules().iter().any(|r| r == name) {
            logs::debug(&format!("Ignoring excluded rule: {name}"));
            return None;
        }
        let enabled_by_default = {
            let _timer = logs::debug_time(format!("Importing rule: {name};"));
            match exc::catch(def.enabled_by_default) {
                Ok(enabled) => enabled,
                Err(e) => {
                    logs::exception(&format!("Rule {name} failed to load"), &e);
                    return None;
                }
            }
        };
        let priority = settings().borrow().priority(name).unwrap_or(def.priority);
        let match_ = def.match_;
        let get_new_command = def.get_new_command;
        Some(Rule {
            name: name.to_string(),
            match_: Rc::new(match_),
            get_new_command: Rc::new(get_new_command),
            enabled_by_default,
            side_effect: def.side_effect.map(|f| SideEffect::new(name, f)),
            priority,
            requires_output: def.requires_output,
        })
    }

    /// `rule.is_enabled`
    pub fn is_enabled(&self) -> bool {
        let s = settings();
        let s = s.borrow();
        s.rules_contains(&self.name) || (self.enabled_by_default && s.rules_contain_all_enabled())
    }

    /// `rule.is_match(command)`; exceptions in `match` are logged and treated as no match.
    pub fn is_match(&self, command: &Command) -> bool {
        if command.output.is_none() && self.requires_output {
            return false;
        }
        let result = {
            let _timer = logs::debug_time(format!("Trying rule: {};", self.name));
            exc::catch(|| (self.match_)(command))
        };
        match result {
            Ok(matched) => matched,
            Err(e) => {
                logs::rule_failed(&self.name, &e);
                false
            }
        }
    }

    /// `rule.get_corrected_commands(command)`
    pub fn get_corrected_commands(&self, command: &Command) -> Vec<CorrectedCommand> {
        let new_command = (self.get_new_command)(command);
        if new_command == NewCommand::PyNone {
            return vec![CorrectedCommand {
                script_is_none: true,
                ..CorrectedCommand::new("None", self.side_effect.clone(), self.priority)
            }];
        }
        new_command
            .into_vec()
            .into_iter()
            .enumerate()
            .map(|(n, script)| CorrectedCommand::new(script, self.side_effect.clone(), (n as i64 + 1) * self.priority))
            .collect()
    }
}

/// Corrected by rule command.
#[derive(Clone)]
pub struct CorrectedCommand {
    /// The script, or `"None"` (how Python formats it) when `script_is_none`.
    pub script: String,
    /// The rule returned `None` instead of a script.
    pub script_is_none: bool,
    pub side_effect: Option<SideEffect>,
    pub priority: i64,
}

impl CorrectedCommand {
    pub fn new(script: impl Into<String>, side_effect: Option<SideEffect>, priority: i64) -> Self {
        CorrectedCommand { script: script.into(), script_is_none: false, side_effect, priority }
    }

    /// Script printed for the shell; with `repeat` a second `fuck` call is appended.
    pub fn get_script(&self) -> String {
        let s = settings();
        let (repeat, debug) = {
            let s = s.borrow();
            (s.repeat(), s.debug())
        };
        if repeat {
            if self.script_is_none {
                panic!("TypeError: sequence item 0: expected str instance, NoneType found");
            }
            let sh = shell();
            let repeat_fuck = format!(
                "{} --repeat {}--force-command {}",
                get_alias(),
                if debug { "--debug " } else { "" },
                sh.quote(&self.script)
            );
            sh.or_(&[&self.script, &repeat_fuck])
        } else {
            if self.script_is_none {
                panic!("TypeError: write() argument must be str, not None");
            }
            self.script.clone()
        }
    }

    /// Runs the command from the rule for the passed command.
    pub fn run(&self, old_cmd: &Command) {
        if let Some(side_effect) = &self.side_effect {
            (side_effect.func)(old_cmd, &self.script);
        }
        if settings().borrow().alter_history() {
            shell().put_to_history(&self.script);
        }
        logs::debug(&format!(
            "PYTHONIOENCODING: {}",
            crate::os::environ_get("PYTHONIOENCODING").unwrap_or_else(|| "!!not-set!!".into())
        ));
        output::stdout(&self.get_script());
    }
}

impl PartialEq for CorrectedCommand {
    fn eq(&self, other: &Self) -> bool {
        self.script == other.script
            && self.script_is_none == other.script_is_none
            && self.side_effect == other.side_effect
    }
}

impl Eq for CorrectedCommand {}

impl Hash for CorrectedCommand {
    fn hash<H: Hasher>(&self, state: &mut H) {
        self.script.hash(state);
        self.script_is_none.hash(state);
        self.side_effect.as_ref().map(SideEffect::addr).hash(state);
    }
}

impl fmt::Display for CorrectedCommand {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let side_effect = match &self.side_effect {
            Some(s) => format!("{s:?}"),
            None => "None".to_string(),
        };
        write!(f, "CorrectedCommand(script={}, side_effect={}, priority={})", self.script, side_effect, self.priority)
    }
}

impl fmt::Debug for CorrectedCommand {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        fmt::Display::fmt(self, f)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::*;

    #[test]
    fn corrected_command_equality() {
        assert_eq!(CorrectedCommand::new("ls", None, 100), CorrectedCommand::new("ls", None, 200));
        assert_ne!(
            CorrectedCommand::new("ls", None, 100),
            CorrectedCommand::new("ls", Some(SideEffect::new("x", |_, _| {})), 100)
        );
    }

    #[test]
    fn corrected_command_hashable() {
        let set: std::collections::HashSet<CorrectedCommand> =
            [CorrectedCommand::new("ls", None, 100), CorrectedCommand::new("ls", None, 200)].into_iter().collect();
        assert_eq!(set.len(), 1);
        assert!(set.contains(&corrected("ls")));
    }

    #[test]
    fn corrected_command_representable() {
        assert_eq!(
            CorrectedCommand::new("ls", None, 100).to_string(),
            "CorrectedCommand(script=ls, side_effect=None, priority=100)"
        );
        assert_eq!(
            CorrectedCommand::new("echo café", None, 100).to_string(),
            "CorrectedCommand(script=echo café, side_effect=None, priority=100)"
        );
    }

    #[test]
    fn corrected_command_run() {
        for (script, printed, repeat, debug) in [
            ("git branch", "git branch", false, false),
            ("git brunch", "git brunch || fuck --repeat --force-command 'git brunch'", true, false),
            ("git brunch", "git brunch || fuck --repeat --debug --force-command 'git brunch'", true, true),
        ] {
            settings().borrow_mut().set("repeat", repeat);
            settings().borrow_mut().set("debug", debug);
            capture();
            CorrectedCommand::new(script, None, 1000).run(&Command::new(script, ""));
            assert_eq!(capture().0, printed);
        }
    }

    #[test]
    fn rule_from_def_excluded() {
        settings().borrow_mut().set("exclude_rules", vec!["git"]);
        let def = RuleDef::new("git", |_| true, |_| "".into());
        assert!(Rule::from_def(&def).is_none());
    }

    #[test]
    fn rule_from_def_uses_priority_override() {
        settings().borrow_mut().set("priority", crate::pyvalue::PyValue::Dict(vec![("bash".into(), 10.into())]));
        let def = RuleDef { priority: 900, ..RuleDef::new("bash", |_| true, |_| "".into()) };
        assert_eq!(Rule::from_def(&def).unwrap().priority, 10);
        let def = RuleDef { priority: 900, ..RuleDef::new("other", |_| true, |_| "".into()) };
        assert_eq!(Rule::from_def(&def).unwrap().priority, 900);
    }

    #[test]
    fn rule_from_def_failing_import() {
        no_colors();
        capture();
        let def = RuleDef {
            enabled_by_default: || panic!("ImportError: No module named foo..."),
            ..RuleDef::new("git", |_| true, |_| "".into())
        };
        assert!(Rule::from_def(&def).is_none());
        assert!(capture().1.starts_with("[WARN] Rule git failed to load:\n"));
    }

    #[test]
    fn rule_is_enabled() {
        use crate::pyvalue::PyValue;
        let default_rules = PyValue::List(vec![PyValue::AllEnabled]);
        let with_git = PyValue::List(vec![PyValue::AllEnabled, "git".into()]);
        for (rules, enabled_by_default, expected) in [
            (default_rules.clone(), true, true),
            (default_rules, false, false),
            (PyValue::List(vec![]), false, false),
            (PyValue::List(vec![]), true, false),
            (with_git, false, true),
            (PyValue::from(vec!["git"]), false, true),
        ] {
            settings().borrow_mut().set("rules", rules);
            let rule = Rule { enabled_by_default, ..rule("git") };
            assert_eq!(rule.is_enabled(), expected);
        }
    }

    #[test]
    fn rule_match() {
        let r = Rule { match_: Rc::new(|_| false), ..rule("") };
        assert!(!r.is_match(&Command::new("ls", "")));
        let r = Rule { match_: Rc::new(|c: &Command| c.script == "cd .."), ..rule("") };
        assert!(r.is_match(&Command::new("cd ..", "")));
    }

    #[test]
    fn rule_isnt_match_when_rule_failed() {
        no_colors();
        capture();
        let r = Rule { match_: Rc::new(|_| panic!("OSError: Denied")), requires_output: false, ..rule("test") };
        assert!(!r.is_match(&Command::new("ls", "")));
        assert_eq!(capture().1.split('\n').next(), Some("[WARN] Rule test:"));
    }

    #[test]
    fn rule_requires_output() {
        let r = Rule { match_: Rc::new(|_| true), ..rule("") };
        assert!(!r.is_match(&Command::with_output("ls", None)));
        let r = Rule { requires_output: false, ..r };
        assert!(r.is_match(&Command::with_output("ls", None)));
    }

    #[test]
    fn corrected_commands_from_list_and_string() {
        let r = Rule {
            get_new_command: Rc::new(|c: &Command| vec![format!("{}!", c.script), format!("{}@", c.script)].into()),
            priority: 100,
            ..rule("")
        };
        let cmds = r.get_corrected_commands(&Command::new("test", ""));
        assert_eq!(cmds, vec![corrected("test!"), corrected("test@")]);
        assert_eq!((cmds[0].priority, cmds[1].priority), (100, 200));
        let r =
            Rule { get_new_command: Rc::new(|c: &Command| format!("{}!", c.script).into()), priority: 100, ..rule("") };
        let cmds = r.get_corrected_commands(&Command::new("test", ""));
        assert_eq!(cmds, vec![corrected("test!")]);
        assert_eq!(cmds[0].priority, 100);
    }

    #[test]
    fn rule_returning_none_gives_a_correction_that_fails_when_run() {
        let r = Rule { get_new_command: Rc::new(|_: &Command| NewCommand::PyNone), priority: 100, ..rule("") };
        let cmds = r.get_corrected_commands(&Command::new("adb", ""));
        assert_eq!(cmds.len(), 1);
        assert_eq!(cmds[0].to_string(), "CorrectedCommand(script=None, side_effect=None, priority=100)");
        assert_ne!(cmds[0], CorrectedCommand::new("None", None, 100));
        for (repeat, error) in [
            (false, "TypeError: write() argument must be str, not None"),
            (true, "TypeError: sequence item 0: expected str instance, NoneType found"),
        ] {
            settings().borrow_mut().set("repeat", repeat);
            capture();
            let err = crate::exc::catch(|| cmds[0].run(&Command::new("adb", ""))).unwrap_err();
            assert_eq!(err.message, error);
            assert_eq!(capture().0, "");
        }
    }

    #[test]
    fn command_from_raw_script() {
        settings().borrow_mut().set("env", crate::pyvalue::PyValue::Dict(vec![]));
        let calls = std::rc::Rc::new(std::cell::RefCell::new(Vec::new()));
        let seen = calls.clone();
        crate::os::with_hooks(|h| {
            h.run_timeout = Some(Rc::new(move |cmd: &str, env: &[(String, String)], _| {
                seen.borrow_mut().push((cmd.to_string(), env.to_vec()));
                Ok(Some(b"output".to_vec()))
            }))
        });
        let parts: Vec<String> = ["apt-get", "search", "vim"].iter().map(|s| s.to_string()).collect();
        assert_eq!(Command::from_raw_script(&parts), Some(Command::new("apt-get search vim", "output")));
        assert_eq!(calls.borrow()[0], ("apt-get search vim".to_string(), crate::os::environ()));
        for (script, result) in [
            (vec![], None),
            (vec![""], None),
            (vec!["", ""], None),
            (vec!["ls", "-la"], Some("ls -la")),
            (vec!["ls"], Some("ls")),
            (vec!["echo \\ "], Some("echo \\ ")),
            (vec!["echo \\\n"], Some("echo \\\n")),
        ] {
            let raw: Vec<String> = script.iter().map(|s| s.to_string()).collect();
            assert_eq!(Command::from_raw_script(&raw).map(|c| c.script), result.map(str::to_string));
        }
    }
}
