//! Port of `thefuck/conf.py`: settings assembled from `settings.py`, the
//! environment and command line arguments.

use std::cell::RefCell;
use std::rc::Rc;

use crate::argument_parser::Arguments;
use crate::consts;
use crate::exc::{self, Exception};
use crate::logs;
use crate::os;
use crate::pystr;
use crate::pyvalue::{self, PyValue};

/// The settings dictionary (`Settings(dict)`), keeping insertion order.
#[derive(Debug, Clone, PartialEq)]
pub struct Settings {
    values: Vec<(String, PyValue)>,
}

impl Default for Settings {
    fn default() -> Self {
        Settings::defaults()
    }
}

impl Settings {
    /// `Settings(const.DEFAULT_SETTINGS)` (plus the `user_dir` set by the test conftest).
    pub fn defaults() -> Self {
        let mut settings =
            Settings { values: consts::default_settings().into_iter().map(|(k, v)| (k.to_string(), v)).collect() };
        if cfg!(test) {
            settings.set("user_dir", PyValue::Path("~/.thefuck".into()));
        }
        settings
    }

    pub fn get(&self, key: &str) -> Option<&PyValue> {
        self.values.iter().find(|(k, _)| k == key).map(|(_, v)| v)
    }

    pub fn contains(&self, key: &str) -> bool {
        self.get(key).is_some()
    }

    pub fn set(&mut self, key: &str, value: impl Into<PyValue>) {
        let value = value.into();
        match self.values.iter_mut().find(|(k, _)| k == key) {
            Some(entry) => entry.1 = value,
            None => self.values.push((key.to_string(), value)),
        }
    }

    /// `dict.setdefault(key, value)`
    pub fn setdefault(&mut self, key: &str, value: impl Into<PyValue>) {
        if !self.contains(key) {
            self.set(key, value);
        }
    }

    pub fn update(&mut self, pairs: Vec<(String, PyValue)>) {
        for (k, v) in pairs {
            self.set(&k, v);
        }
    }

    pub fn clear(&mut self) {
        self.values.clear();
    }

    pub fn items(&self) -> &[(String, PyValue)] {
        &self.values
    }

    fn truthy(&self, key: &str) -> bool {
        self.get(key).is_some_and(PyValue::truthy)
    }

    fn strings(&self, key: &str) -> Vec<String> {
        self.get(key).map(PyValue::str_items).unwrap_or_default()
    }

    /// `name in settings.rules`
    pub fn rules_contains(&self, name: &str) -> bool {
        self.get("rules").is_some_and(|r| r.items().iter().any(|v| v.as_str() == Some(name)))
    }

    /// `ALL_ENABLED in settings.rules`
    pub fn rules_contain_all_enabled(&self) -> bool {
        self.get("rules").is_some_and(|r| r.items().contains(&PyValue::AllEnabled))
    }

    pub fn exclude_rules(&self) -> Vec<String> {
        self.strings("exclude_rules")
    }

    pub fn wait_command(&self) -> f64 {
        self.get("wait_command").and_then(PyValue::as_number).unwrap_or(3.0)
    }

    pub fn wait_slow_command(&self) -> f64 {
        self.get("wait_slow_command").and_then(PyValue::as_number).unwrap_or(15.0)
    }

    pub fn require_confirmation(&self) -> bool {
        self.truthy("require_confirmation")
    }

    pub fn no_colors(&self) -> bool {
        self.truthy("no_colors")
    }

    pub fn debug(&self) -> bool {
        self.truthy("debug")
    }

    pub fn alter_history(&self) -> bool {
        self.truthy("alter_history")
    }

    pub fn repeat(&self) -> bool {
        self.truthy("repeat")
    }

    pub fn instant_mode(&self) -> bool {
        self.truthy("instant_mode")
    }

    /// `settings.priority.get(name)`
    pub fn priority(&self, name: &str) -> Option<i64> {
        self.get("priority").and_then(|p| p.dict_get(name)).and_then(PyValue::as_int)
    }

    /// `settings.history_limit` when truthy.
    pub fn history_limit(&self) -> Option<i64> {
        self.get("history_limit").filter(|v| v.truthy()).and_then(PyValue::as_int)
    }

    pub fn slow_commands(&self) -> Vec<String> {
        self.strings("slow_commands")
    }

    pub fn num_close_matches(&self) -> i64 {
        self.get("num_close_matches").and_then(PyValue::as_int).unwrap_or(3)
    }

    /// `settings.env` as `(key, value)` pairs.
    pub fn env(&self) -> Vec<(String, String)> {
        match self.get("env") {
            Some(PyValue::Dict(items)) => items.iter().map(|(k, v)| (k.to_str(), v.to_str())).collect(),
            _ => Vec::new(),
        }
    }

    pub fn excluded_search_path_prefixes(&self) -> Vec<String> {
        self.strings("excluded_search_path_prefixes")
    }

    pub fn user_dir(&self) -> String {
        self.get("user_dir").map(PyValue::to_str).unwrap_or_default()
    }

    /// `pformat(settings)` as printed by the debug log.
    pub fn pformat(&self) -> String {
        let mut items: Vec<&(String, PyValue)> = self.values.iter().collect();
        items.sort_by(|a, b| a.0.cmp(&b.0));
        let dict = PyValue::Dict(items.into_iter().map(|(k, v)| (PyValue::from(k.as_str()), v.clone())).collect());
        crate::pprint::pformat(&dict)
    }
}

thread_local! {
    static SETTINGS: Rc<RefCell<Settings>> = Rc::new(RefCell::new(Settings::defaults()));
}

/// The global `settings` object of the current thread.
pub fn settings() -> Rc<RefCell<Settings>> {
    SETTINGS.with(Rc::clone)
}

/// `pathlib.Path(*parts)` string normalisation (no `..` resolution).
pub fn path_str(parts: &[&str]) -> String {
    let joined = crate::pypath::join(parts[0], &parts[1..]);
    let sep = crate::pypath::SEP;
    let unified = if cfg!(windows) { joined.replace('/', "\\") } else { joined };
    let absolute = unified.starts_with(sep);
    let comps: Vec<&str> = unified.split(sep).filter(|c| !c.is_empty() && *c != ".").collect();
    let body = comps.join(sep);
    if absolute {
        format!("{sep}{body}")
    } else if body.is_empty() {
        ".".into()
    } else {
        body
    }
}

fn get_user_dir_path() -> String {
    let xdg_config_home = os::environ_get("XDG_CONFIG_HOME").unwrap_or_else(|| "~/.config".into());
    let user_dir = os::expanduser(&path_str(&[&xdg_config_home, "thefuck"]));
    let legacy_user_dir = os::expanduser(&path_str(&["~", ".thefuck"]));
    if os::is_dir(&legacy_user_dir) {
        crate::output::stderr(&format!(
            "UserWarning: Config path {legacy_user_dir} is deprecated. Please move to {user_dir}\n"
        ));
        legacy_user_dir
    } else {
        user_dir
    }
}

fn setup_user_dir() {
    let user_dir = get_user_dir_path();
    let rules_dir = path_str(&[&user_dir, "rules"]);
    if !os::is_dir(&rules_dir)
        && let Err(e) = os::create_dir_all(&rules_dir)
    {
        panic!("OSError: {e}: '{rules_dir}'");
    }
    settings().borrow_mut().set("user_dir", PyValue::Path(user_dir));
}

/// Content written to a new `settings.py`.
pub fn settings_file_template() -> String {
    let mut content = consts::SETTINGS_HEADER.to_string();
    for (key, value) in consts::default_settings() {
        content.push_str(&format!("# {} = {}\n", key, value.repr()));
    }
    content
}

fn settings_path() -> String {
    path_str(&[&settings().borrow().user_dir(), "settings.py"])
}

fn init_settings_file() {
    let path = settings_path();
    if !os::is_file(&path) {
        let mut content = settings_file_template();
        if cfg!(windows) {
            content = content.replace('\n', "\r\n");
        }
        if let Err(e) = os::write_string(&path, &content) {
            panic!("OSError: {e}: '{path}'");
        }
    }
}

fn settings_from_file() -> Vec<(String, PyValue)> {
    let path = settings_path();
    let source = os::read_bytes(&path).unwrap_or_else(|e| panic!("OSError: {e}: '{path}'"));
    let source = String::from_utf8(source).unwrap_or_else(|_| panic!("SyntaxError: Non-UTF-8 code in file {path}"));
    let namespace = pyvalue::eval_settings_source(&source).unwrap_or_else(|e| panic!("{e}"));
    consts::default_settings()
        .into_iter()
        .filter_map(|(key, _)| namespace.iter().find(|(n, _)| n == key).map(|(_, v)| (key.to_string(), v.clone())))
        .collect()
}

fn rules_from_env(val: &str) -> PyValue {
    let parts: Vec<&str> = val.split(':').collect();
    let mut rules: Vec<PyValue> = Vec::new();
    if parts.contains(&"DEFAULT_RULES") {
        rules.push(PyValue::AllEnabled);
        rules.extend(parts.iter().filter(|r| **r != "DEFAULT_RULES").map(|r| PyValue::from(*r)));
    } else {
        rules.extend(parts.iter().map(|r| PyValue::from(*r)));
    }
    PyValue::List(rules)
}

fn priority_from_env(val: &str) -> PyValue {
    let mut pairs: Vec<(PyValue, PyValue)> = Vec::new();
    for part in val.split(':') {
        let pieces: Vec<&str> = part.split('=').collect();
        if pieces.len() != 2 {
            continue;
        }
        let Some(priority) = pystr::parse_int(pieces[1]) else { continue };
        let key = PyValue::from(pieces[0]);
        pairs.retain(|(k, _)| *k != key);
        pairs.push((key, PyValue::Int(priority)));
    }
    PyValue::Dict(pairs)
}

fn val_from_env(env: &str, attr: &str) -> PyValue {
    let val = os::environ_get(env).expect("checked by caller");
    match attr {
        "rules" | "exclude_rules" => rules_from_env(&val),
        "priority" => priority_from_env(&val),
        "wait_command" | "history_limit" | "wait_slow_command" | "num_close_matches" => {
            PyValue::Int(pystr::parse_int(&val).unwrap_or_else(|| {
                panic!("ValueError: invalid literal for int() with base 10: {}", crate::pyvalue::str_repr(&val))
            }))
        }
        "require_confirmation" | "no_colors" | "debug" | "alter_history" | "instant_mode" => {
            PyValue::Bool(val.to_lowercase() == "true")
        }
        "slow_commands" | "excluded_search_path_prefixes" => PyValue::List(val.split(':').map(PyValue::from).collect()),
        _ => PyValue::Str(val),
    }
}

fn settings_from_env() -> Vec<(String, PyValue)> {
    consts::ENV_TO_ATTR
        .iter()
        .filter(|(env, _)| os::environ_contains(env))
        .map(|(env, attr)| (attr.to_string(), val_from_env(env, attr)))
        .collect()
}

fn settings_from_args(args: Option<&Arguments>) -> Vec<(String, PyValue)> {
    let Some(args) = args else { return Vec::new() };
    let mut from_args = Vec::new();
    if args.yes {
        from_args.push(("require_confirmation".to_string(), PyValue::Bool(!args.yes)));
    }
    if args.debug {
        from_args.push(("debug".to_string(), PyValue::Bool(args.debug)));
    }
    if args.repeat {
        from_args.push(("repeat".to_string(), PyValue::Bool(args.repeat)));
    }
    from_args
}

fn apply(result: Result<Vec<(String, PyValue)>, Exception>, title: &str) {
    match result {
        Ok(values) => settings().borrow_mut().update(values),
        Err(e) => logs::exception(title, &e),
    }
}

/// `settings.init(args)`: fills settings from `settings.py`, env and args.
pub fn init(args: Option<&Arguments>) {
    setup_user_dir();
    init_settings_file();
    apply(exc::catch(settings_from_file), "Can't load settings from file");
    apply(exc::catch(settings_from_env), "Can't load settings from env");
    settings().borrow_mut().update(settings_from_args(args));
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::*;

    fn write_settings_file(source: &str) -> TempDir {
        let dir = TempDir::new();
        let config = dir.join("config");
        std::fs::create_dir_all(format!("{config}/thefuck")).unwrap();
        std::fs::write(format!("{config}/thefuck/settings.py"), source).unwrap();
        set_env("XDG_CONFIG_HOME", &config);
        set_env("HOME", &dir.join("home"));
        dir
    }

    #[test]
    fn test_settings_defaults() {
        let _dir = write_settings_file("");
        init(None);
        let s = settings();
        for (key, val) in consts::default_settings() {
            assert_eq!(s.borrow().get(key), Some(&val), "{key}");
        }
    }

    #[test]
    fn test_from_file() {
        let _dir = write_settings_file(
            "rules = ['test']\nwait_command = 10\nrequire_confirmation = True\nno_colors = True\npriority = {'vim': 100}\nexclude_rules = ['git']\n",
        );
        init(None);
        let s = settings();
        let s = s.borrow();
        assert_eq!(s.get("rules").unwrap(), &PyValue::from(vec!["test"]));
        assert_eq!(s.wait_command(), 10.0);
        assert!(s.require_confirmation());
        assert!(s.no_colors());
        assert_eq!(s.priority("vim"), Some(100));
        assert_eq!(s.exclude_rules(), vec!["git"]);
    }

    #[test]
    fn test_from_file_with_default() {
        let _dir = write_settings_file(
            "from thefuck.const import DEFAULT_RULES\nrules = DEFAULT_RULES + ['test']\nwait_command = 10\nexclude_rules = []\nrequire_confirmation = True\nno_colors = True\n",
        );
        init(None);
        assert_eq!(settings().borrow().get("rules").unwrap(), &PyValue::List(vec![PyValue::AllEnabled, "test".into()]));
    }

    #[test]
    fn broken_settings_file_is_reported_and_ignored() {
        let _dir = write_settings_file("rules = [\n");
        capture();
        init(None);
        let (_, err) = capture();
        assert!(err.starts_with("\u{1b}[41m\u{1b}[37m\u{1b}[1m[WARN] Can't load settings from file:"), "{err}");
        assert!(settings().borrow().rules_contain_all_enabled());
    }

    #[test]
    fn test_from_env() {
        let _dir = write_settings_file("");
        for (k, v) in [
            ("THEFUCK_RULES", "bash:lisp"),
            ("THEFUCK_EXCLUDE_RULES", "git:vim"),
            ("THEFUCK_WAIT_COMMAND", "55"),
            ("THEFUCK_REQUIRE_CONFIRMATION", "true"),
            ("THEFUCK_NO_COLORS", "false"),
            ("THEFUCK_PRIORITY", "bash=10:lisp=wrong:vim=15"),
            ("THEFUCK_WAIT_SLOW_COMMAND", "999"),
            ("THEFUCK_SLOW_COMMANDS", "lein:react-native:./gradlew"),
            ("THEFUCK_NUM_CLOSE_MATCHES", "359"),
            ("THEFUCK_EXCLUDED_SEARCH_PATH_PREFIXES", "/media/:/mnt/"),
        ] {
            set_env(k, v);
        }
        init(None);
        let s = settings();
        let s = s.borrow();
        assert_eq!(s.get("rules").unwrap(), &PyValue::from(vec!["bash", "lisp"]));
        assert_eq!(s.exclude_rules(), vec!["git", "vim"]);
        assert_eq!(s.wait_command(), 55.0);
        assert!(s.require_confirmation());
        assert!(!s.no_colors());
        assert_eq!(s.get("priority").unwrap().repr(), "{'bash': 10, 'vim': 15}");
        assert_eq!(s.wait_slow_command(), 999.0);
        assert_eq!(s.slow_commands(), vec!["lein", "react-native", "./gradlew"]);
        assert_eq!(s.num_close_matches(), 359);
        assert_eq!(s.excluded_search_path_prefixes(), vec!["/media/", "/mnt/"]);
    }

    #[test]
    fn test_from_env_with_default() {
        let _dir = write_settings_file("");
        set_env("THEFUCK_RULES", "DEFAULT_RULES:bash:lisp");
        init(None);
        assert_eq!(
            settings().borrow().get("rules").unwrap(),
            &PyValue::List(vec![PyValue::AllEnabled, "bash".into(), "lisp".into()])
        );
    }

    #[test]
    fn invalid_env_value_discards_all_env_settings() {
        let _dir = write_settings_file("");
        set_env("THEFUCK_WAIT_COMMAND", "x");
        set_env("THEFUCK_DEBUG", "true");
        capture();
        init(None);
        let (_, err) = capture();
        assert!(err.contains("Can't load settings from env"));
        assert!(!settings().borrow().debug());
    }

    #[test]
    fn test_settings_from_args() {
        let _dir = write_settings_file("");
        init(Some(&Arguments { yes: true, debug: true, repeat: true, ..Default::default() }));
        let s = settings();
        assert!(!s.borrow().require_confirmation());
        assert!(s.borrow().debug());
        assert!(s.borrow().repeat());
    }

    #[test]
    fn settings_file_is_created_with_defaults_and_kept() {
        let dir = TempDir::new();
        set_env("XDG_CONFIG_HOME", &dir.join("cfg"));
        set_env("HOME", &dir.join("home"));
        init(None);
        let path = format!("{}/cfg/thefuck/settings.py", dir.path());
        let content = std::fs::read_to_string(&path).unwrap().replace("\r\n", "\n");
        assert!(content.starts_with(consts::SETTINGS_HEADER));
        for (k, v) in consts::default_settings() {
            assert!(content.contains(&format!("# {} = {}\n", k, v.repr())));
        }
        assert!(std::path::Path::new(&format!("{}/cfg/thefuck/rules", dir.path())).is_dir());
        std::fs::write(&path, "debug = True\n").unwrap();
        init(None);
        assert_eq!(std::fs::read_to_string(&path).unwrap(), "debug = True\n");
    }

    #[test]
    #[cfg(unix)]
    fn test_get_user_dir_path() {
        let dir = TempDir::new();
        let home = dir.join("home");
        set_env("HOME", &home);
        for (legacy_exists, xdg, expected) in [
            (false, "~/.config", format!("{home}/.config/thefuck")),
            (false, "/user/test/config/", "/user/test/config/thefuck".to_string()),
            (true, "~/.config", format!("{home}/.thefuck")),
            (true, "/user/test/config/", format!("{home}/.thefuck")),
        ] {
            let legacy = format!("{home}/.thefuck");
            if legacy_exists {
                std::fs::create_dir_all(&legacy).unwrap();
            } else {
                let _ = std::fs::remove_dir_all(&legacy);
            }
            set_env("XDG_CONFIG_HOME", xdg);
            assert_eq!(get_user_dir_path(), expected);
        }
    }
}
