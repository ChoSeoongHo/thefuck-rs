//! Port of `thefuck/utils.py`.

use std::any::Any;
use std::cell::{Cell, RefCell};
use std::collections::HashMap;
use std::rc::Rc;

use crate::conf::settings;
use crate::difflib;
use crate::logs;
use crate::os;
use crate::pyre;
use crate::pystr;
use crate::pyvalue::PyValue;
use crate::shells::shell;
use crate::types::Command;

// ---------------------------------------------------------------------------
// memoize
// ---------------------------------------------------------------------------

type Memo = HashMap<(&'static str, String), Rc<dyn Any>>;

thread_local! {
    static MEMO: RefCell<Memo> = RefCell::new(HashMap::new());
    static MEMOIZE_DISABLED: Cell<bool> = const { Cell::new(false) };
    static CACHE_DISABLED: Cell<bool> = const { Cell::new(cfg!(test)) };
}

/// `memoize.disabled = value`
pub fn set_memoize_disabled(disabled: bool) {
    MEMOIZE_DISABLED.with(|d| d.set(disabled));
}

/// `cache.disabled = value`
pub fn set_cache_disabled(disabled: bool) {
    CACHE_DISABLED.with(|d| d.set(disabled));
}

/// `cache.disabled`
pub fn cache_disabled() -> bool {
    CACHE_DISABLED.with(Cell::get)
}

/// `@memoize`: caches `f()` for `(space, key)` in the current thread.
pub fn memoize<V: Clone + 'static>(space: &'static str, key: &str, f: impl FnOnce() -> V) -> V {
    if MEMOIZE_DISABLED.with(Cell::get) {
        return f();
    }
    let map_key = (space, key.to_string());
    if let Some(found) = MEMO.with(|m| m.borrow().get(&map_key).cloned())
        && let Some(value) = found.downcast_ref::<V>()
    {
        return value.clone();
    }
    let value = f();
    MEMO.with(|m| m.borrow_mut().insert(map_key, Rc::new(value.clone())));
    value
}

// ---------------------------------------------------------------------------
// cache
// ---------------------------------------------------------------------------

/// Values that can be stored in the persistent cache.
pub trait CacheValue: Sized {
    fn to_json(&self) -> serde_json::Value;
    fn from_json(value: &serde_json::Value) -> Option<Self>;
}

impl CacheValue for String {
    fn to_json(&self) -> serde_json::Value {
        serde_json::Value::String(self.clone())
    }
    fn from_json(value: &serde_json::Value) -> Option<Self> {
        value.as_str().map(str::to_string)
    }
}

impl CacheValue for Vec<String> {
    fn to_json(&self) -> serde_json::Value {
        serde_json::Value::Array(self.iter().map(|s| serde_json::Value::String(s.clone())).collect())
    }
    fn from_json(value: &serde_json::Value) -> Option<Self> {
        value.as_array()?.iter().map(|v| v.as_str().map(str::to_string)).collect()
    }
}

impl CacheValue for Vec<(String, String)> {
    fn to_json(&self) -> serde_json::Value {
        serde_json::Value::Array(
            self.iter().map(|(k, v)| serde_json::Value::Array(vec![k.clone().into(), v.clone().into()])).collect(),
        )
    }
    fn from_json(value: &serde_json::Value) -> Option<Self> {
        value
            .as_array()?
            .iter()
            .map(|pair| {
                let pair = pair.as_array()?;
                Some((pair.first()?.as_str()?.to_string(), pair.get(1)?.as_str()?.to_string()))
            })
            .collect()
    }
}

struct CacheDb {
    path: Option<String>,
    data: serde_json::Map<String, serde_json::Value>,
}

thread_local! {
    static CACHE_DB: RefCell<Option<CacheDb>> = const { RefCell::new(None) };
}

fn cache_dir() -> std::io::Result<String> {
    let default = os::expanduser("~/.cache");
    let dir = os::environ_get("XDG_CACHE_HOME").unwrap_or(default);
    if let Err(e) = os::create_dir_all(&dir)
        && !os::is_dir(&dir)
    {
        return Err(e);
    }
    Ok(dir)
}

fn open_cache_db() -> CacheDb {
    match cache_dir() {
        Ok(dir) => {
            let path = crate::conf::path_str(&[&dir, "thefuck-rs.json"]);
            let data = os::read_to_string(&path)
                .ok()
                .and_then(|s| serde_json::from_str::<serde_json::Value>(&s).ok())
                .and_then(|v| v.as_object().cloned());
            if data.is_none() && os::exists(&path) {
                logs::warn("Removing possibly out-dated cache");
                let _ = os::remove_file(&path);
            }
            CacheDb { path: Some(path), data: data.unwrap_or_default() }
        }
        Err(e) => {
            logs::exception("Unable to init cache", &crate::exc::Exception::new(format!("OSError: {e}")));
            CacheDb { path: None, data: serde_json::Map::new() }
        }
    }
}

fn mtime_str(path: &str) -> String {
    match os::getmtime(path) {
        Ok(mtime) => crate::pyvalue::float_repr(mtime),
        Err(_) => "0".to_string(),
    }
}

/// `@cache(*depends_on)`: caches `f()` on disk until a file in `depends_on` changes.
/// Like the original, the cached function is memoized as well.
pub fn cache<V: Clone + CacheValue + 'static>(depends_on: &[&str], key: &str, f: impl FnOnce() -> V) -> V {
    let depends: Vec<String> = depends_on
        .iter()
        .map(|name| {
            let expanded = os::expanduser(name);
            let absolute = if crate::pypath::isabs(&expanded) {
                expanded
            } else {
                crate::pypath::join(&os::getcwd(), &[&expanded])
            };
            absolute.replace('\\', "/")
        })
        .collect();
    let memo_key = format!("{key}:{depends:?}");
    let db_key = memo_key.clone();
    memoize("utils.cache", &memo_key, move || {
        if CACHE_DISABLED.with(Cell::get) {
            return f();
        }
        let etag = depends.iter().map(|p| mtime_str(p)).collect::<Vec<_>>().join(".");
        let cached = CACHE_DB.with(|db| {
            let mut db = db.borrow_mut();
            let db = db.get_or_insert_with(open_cache_db);
            db.data.get(&db_key).and_then(|entry| {
                if entry.get("etag").and_then(|e| e.as_str()) == Some(etag.as_str()) {
                    entry.get("value").and_then(V::from_json)
                } else {
                    None
                }
            })
        });
        if let Some(value) = cached {
            return value;
        }
        let value = f();
        CACHE_DB.with(|db| {
            let mut db = db.borrow_mut();
            let db = db.get_or_insert_with(open_cache_db);
            db.data.insert(db_key.clone(), serde_json::json!({"etag": etag, "value": value.to_json()}));
            if let Some(path) = &db.path {
                let tmp = format!("{path}.tmp");
                let serialized = serde_json::Value::Object(db.data.clone()).to_string();
                if os::write_string(&tmp, &serialized).is_ok() {
                    let _ = std::fs::rename(os::resolve(&tmp), os::resolve(path));
                }
            }
        });
        value
    })
}

// ---------------------------------------------------------------------------
// helpers used by rules
// ---------------------------------------------------------------------------

/// `which(program)` (memoized `shutil.which`).
pub fn which(program: &str) -> Option<String> {
    if os::with_hooks(|h| h.which.is_some()) {
        return os::which(program);
    }
    memoize("utils.which", program, || os::which(program))
}

/// `@default_settings(params)`: adds default values to settings if not present.
pub fn default_settings(params: &[(&str, PyValue)]) {
    let s = settings();
    let mut s = s.borrow_mut();
    for (k, v) in params {
        s.setdefault(k, v.clone());
    }
}

/// `get_closest(word, possibilities, cutoff, fallback_to_first)`.
/// Panics like `IndexError` when falling back on an empty list.
pub fn get_closest_opt<S: AsRef<str>>(
    word: &str,
    possibilities: &[S],
    cutoff: f64,
    fallback_to_first: bool,
) -> Option<String> {
    match difflib::get_close_matches(word, possibilities, 1, cutoff).into_iter().next() {
        Some(found) => Some(found),
        None if fallback_to_first => Some(
            possibilities
                .first()
                .map(|p| p.as_ref().to_string())
                .unwrap_or_else(|| panic!("IndexError: list index out of range")),
        ),
        None => None,
    }
}

/// `get_closest(word, possibilities)` with the default cutoff and fallback.
pub fn get_closest<S: AsRef<str>>(word: &str, possibilities: &[S]) -> String {
    get_closest_opt(word, possibilities, 0.6, true).expect("fallback always yields a value")
}

/// `get_close_matches(word, possibilities)` with `n = settings.num_close_matches`.
pub fn get_close_matches<S: AsRef<str>>(word: &str, possibilities: &[S]) -> Vec<String> {
    let n = settings().borrow().num_close_matches();
    difflib::get_close_matches(word, possibilities, n, 0.6)
}

/// `get_close_matches(word, possibilities, n, cutoff)`; `n = None` uses the setting.
pub fn get_close_matches_with<S: AsRef<str>>(
    word: &str,
    possibilities: &[S],
    n: Option<i64>,
    cutoff: f64,
) -> Vec<String> {
    let n = n.unwrap_or_else(|| settings().borrow().num_close_matches());
    difflib::get_close_matches(word, possibilities, n, cutoff)
}

pub fn include_path_in_search(path: &str) -> bool {
    !settings().borrow().excluded_search_path_prefixes().iter().any(|p| path.starts_with(p.as_str()))
}

#[cfg(test)]
thread_local! {
    static EXECUTABLES_MOCK: RefCell<Option<Vec<String>>> = const { RefCell::new(None) };
    static VALID_HISTORY_MOCK: RefCell<Option<Vec<String>>> = const { RefCell::new(None) };
}

#[cfg(test)]
pub fn mock_all_executables(value: Option<Vec<String>>) {
    EXECUTABLES_MOCK.with(|m| *m.borrow_mut() = value);
}

#[cfg(test)]
pub fn mock_valid_history(value: Option<Vec<String>>) {
    VALID_HISTORY_MOCK.with(|m| *m.borrow_mut() = value);
}

/// `get_all_executables()`: executables in `PATH` plus shell aliases.
pub fn get_all_executables() -> Vec<String> {
    #[cfg(test)]
    if let Some(mocked) = EXECUTABLES_MOCK.with(|m| m.borrow().clone()) {
        return mocked;
    }
    memoize("utils.get_all_executables", "", || {
        let tf_alias = get_alias();
        let tf_entry_points = ["thefuck", "fuck"];
        let mut bins = Vec::new();
        let path_var = os::environ_get("PATH").unwrap_or_default();
        for path in path_var.split(crate::pypath::PATHSEP) {
            if !include_path_in_search(path) {
                continue;
            }
            for name in os::listdir(if path.is_empty() { "." } else { path }).unwrap_or_default() {
                let full = if path.is_empty() { name.clone() } else { crate::pypath::join(path, &[&name]) };
                if os::is_dir(&full) || tf_entry_points.contains(&name.as_str()) {
                    continue;
                }
                bins.push(name);
            }
        }
        let aliases = shell().get_aliases().into_iter().map(|(name, _)| name).filter(|a| *a != tf_alias);
        bins.extend(aliases);
        bins
    })
}

/// `replace_argument(script, from_, to)`
pub fn replace_argument(script: &str, from: &str, to: &str) -> String {
    let pattern = format!(" {}$", pyre::escape(from));
    let replaced_in_the_end = pyre::sub_flags(&pattern, &format!(" {to}"), script, 1, 0);
    if replaced_in_the_end != script {
        replaced_in_the_end
    } else {
        script.replacen(&format!(" {from} "), &format!(" {to} "), 1)
    }
}

/// `get_all_matched_commands(stderr, separator)`
pub fn get_all_matched_commands(stderr: &str, separators: &[&str]) -> Vec<String> {
    let mut should_yield = false;
    let mut result = Vec::new();
    for line in stderr.split('\n') {
        if separators.iter().any(|sep| line.contains(sep)) {
            should_yield = true;
        } else if should_yield && !line.is_empty() {
            result.push(pystr::strip(line).to_string());
        }
    }
    result
}

/// `get_all_matched_commands(stderr)` with the default `'Did you mean'` separator.
pub fn get_all_matched_commands_default(stderr: &str) -> Vec<String> {
    get_all_matched_commands(stderr, &["Did you mean"])
}

/// `replace_command(command, broken, matched)`: helper for `*_no_command` rules.
pub fn replace_command<S: AsRef<str>>(command: &Command, broken: &str, matched: &[S]) -> Vec<String> {
    get_close_matches_with(broken, matched, None, 0.1)
        .into_iter()
        .map(|new_cmd| replace_argument(&command.script, broken, pystr::strip(&new_cmd)))
        .collect()
}

/// `is_app(command, *app_names, at_least=at_least)`
pub fn is_app(command: &Command, app_names: &[&str], at_least: usize) -> bool {
    let parts = command.script_parts();
    if parts.len() > at_least {
        let name = crate::pypath::basename(&parts[0]);
        return app_names.contains(&name.as_str());
    }
    false
}

/// `@for_app(*app_names)`: runs `f` only when the command is for one of the apps.
pub fn for_app(command: &Command, app_names: &[&str], f: impl FnOnce(&Command) -> bool) -> bool {
    for_app_at_least(command, app_names, 0, f)
}

/// `@for_app(*app_names, at_least=n)`
pub fn for_app_at_least(
    command: &Command,
    app_names: &[&str],
    at_least: usize,
    f: impl FnOnce(&Command) -> bool,
) -> bool {
    is_app(command, app_names, at_least) && f(command)
}

/// `get_alias()`
pub fn get_alias() -> String {
    os::environ_get("TF_ALIAS").unwrap_or_else(|| "fuck".to_string())
}

/// `get_valid_history_without_current(command)`
pub fn get_valid_history_without_current(command: &Command) -> Vec<String> {
    #[cfg(test)]
    if let Some(mocked) = VALID_HISTORY_MOCK.with(|m| m.borrow().clone()) {
        return mocked;
    }
    let key = format!("{:?}", command);
    memoize("utils.get_valid_history_without_current", &key, || {
        let sh = shell();
        let history = sh.get_history();
        let tf_alias = get_alias();
        let mut executables: Vec<String> = get_all_executables();
        executables.extend(sh.get_builtin_commands().iter().map(|s| s.to_string()));

        let mut not_corrected = Vec::new();
        let mut previous: Option<&String> = None;
        for line in &history {
            if let Some(prev) = previous
                && *line != tf_alias
            {
                not_corrected.push(prev.clone());
            }
            previous = Some(line);
        }
        if let Some(last) = history.last() {
            not_corrected.push(last.clone());
        }

        not_corrected
            .into_iter()
            .filter(|line| {
                !line.starts_with(&tf_alias)
                    && *line != command.script
                    && executables.iter().any(|e| e == line.split(' ').next().unwrap_or(""))
            })
            .collect()
    })
}

/// `format_raw_script(raw_script)`
pub fn format_raw_script(raw_script: &[String]) -> String {
    pystr::lstrip(&raw_script.join(" ")).to_string()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::*;

    #[test]
    fn test_default_settings() {
        for (override_, old, new) in [
            (vec![("key", "val")], vec![], vec![("key", "val")]),
            (vec![("key", "new-val")], vec![("key", "val")], vec![("key", "val")]),
            (
                vec![("key", "new-val"), ("unset", "unset")],
                vec![("key", "val")],
                vec![("key", "val"), ("unset", "unset")],
            ),
        ] {
            settings().borrow_mut().clear();
            for (k, v) in old {
                settings().borrow_mut().set(k, v);
            }
            let params: Vec<(&str, PyValue)> = override_.iter().map(|(k, v)| (*k, PyValue::from(*v))).collect();
            default_settings(&params);
            let expected: Vec<(String, PyValue)> =
                new.iter().map(|(k, v)| (k.to_string(), PyValue::from(*v))).collect();
            assert_eq!(settings().borrow().items(), expected.as_slice());
        }
    }

    #[test]
    fn test_memoize() {
        let calls = Cell::new(0);
        let f = || {
            calls.set(calls.get() + 1);
            1
        };
        memoize("test", "", f);
        memoize("test", "", f);
        assert_eq!(calls.get(), 1);
    }

    #[test]
    fn test_no_memoize() {
        set_memoize_disabled(true);
        let calls = Cell::new(0);
        let f = || {
            calls.set(calls.get() + 1);
            1
        };
        memoize("test", "", f);
        memoize("test", "", f);
        assert_eq!(calls.get(), 2);
    }

    #[test]
    fn test_get_closest() {
        assert_eq!(get_closest("brnch", &["branch", "status"]), "branch");
        assert_eq!(get_closest("st", &["status", "reset"]), "status");
        assert_eq!(get_closest_opt("st", &["status", "reset"], 0.6, false), None);
    }

    #[test]
    fn test_get_close_matches_uses_setting() {
        settings().borrow_mut().set("num_close_matches", 1);
        assert_eq!(get_close_matches("ab", &["ab", "abc"]).len(), 1);
        assert_eq!(get_close_matches_with("ab", &["ab", "abc"], Some(2), 0.6).len(), 2);
    }

    #[test]
    fn test_get_all_executables() {
        set_memoize_disabled(true);
        mock_aliases(&[("vim", ""), ("apt-get", ""), ("fsck", ""), ("fuck", "")]);
        let all = get_all_executables();
        assert!(all.contains(&"vim".to_string()));
        assert!(all.contains(&"fsck".to_string()));
        assert!(!all.contains(&"fuck".to_string()));
    }

    #[test]
    fn test_get_all_executables_pathsep_and_exclusions() {
        set_memoize_disabled(true);
        let sep = crate::pypath::PATHSEP;
        let dirs = if cfg!(windows) {
            vec!["C:\\foo", "C:\\bar", "C:\\baz", "C:\\foo\\bar", "Z:\\foo"]
        } else {
            vec!["/foo", "/bar", "/baz", "/foo/bar", "/mnt/foo"]
        };
        set_env("PATH", &dirs.join(sep));
        settings().borrow_mut().set("excluded_search_path_prefixes", vec![dirs[4]]);
        let listed = Rc::new(RefCell::new(Vec::new()));
        let seen = listed.clone();
        os::with_hooks(|h| {
            h.listdir = Some(Rc::new(move |p: &str| {
                seen.borrow_mut().push(p.to_string());
                Ok(vec![])
            }))
        });
        get_all_executables();
        assert_eq!(*listed.borrow(), dirs[..4].iter().map(|s| s.to_string()).collect::<Vec<_>>());
    }

    #[test]
    fn test_replace_argument() {
        assert_eq!(replace_argument("apt-get instol vim", "instol", "install"), "apt-get install vim");
        assert_eq!(replace_argument("git brnch", "brnch", "branch"), "git branch");
    }

    #[test]
    fn test_get_all_matched_commands() {
        assert_eq!(
            get_all_matched_commands_default(
                "git: 'cone' is not a git command. See 'git --help'.\n\nDid you mean one of these?\n\tclone"
            ),
            vec!["clone"]
        );
        assert_eq!(
            get_all_matched_commands_default(
                "git: 're' is not a git command. See 'git --help'.\n\nDid you mean one of these?\n\trebase\n\treset\n\tgrep\n\trm"
            ),
            vec!["rebase", "reset", "grep", "rm"]
        );
        assert_eq!(
            get_all_matched_commands_default(
                "tsuru: \"target\" is not a tsuru command. See \"tsuru help\".\n\nDid you mean one of these?\n\tservice-add\n\tservice-bind\n\tservice-doc\n\tservice-info\n\tservice-list\n\tservice-remove\n\tservice-status\n\tservice-unbind"
            ),
            vec![
                "service-add",
                "service-bind",
                "service-doc",
                "service-info",
                "service-list",
                "service-remove",
                "service-status",
                "service-unbind"
            ]
        );
    }

    #[test]
    fn test_is_app_and_for_app() {
        for (script, names, result) in [
            ("/usr/bin/git diff", vec!["git", "hub"], true),
            ("/bin/hdfs dfs -rm foo", vec!["hdfs"], true),
            ("git diff", vec!["git", "hub"], true),
            ("hub diff", vec!["git", "hub"], true),
            ("hg diff", vec!["git", "hub"], false),
        ] {
            assert_eq!(is_app(&Command::new(script, ""), &names, 0), result, "{script}");
            assert_eq!(for_app(&Command::new(script, ""), &names, |_| true), result, "{script}");
        }
    }

    #[test]
    fn test_cache_roundtrip() {
        let dir = TempDir::new();
        set_env("XDG_CACHE_HOME", &dir.path());
        set_cache_disabled(false);
        set_memoize_disabled(true);
        let bashrc = dir.join("bashrc");
        std::fs::write(&bashrc, "").unwrap();
        assert_eq!(cache(&[&bashrc], "fn", || "test".to_string()), "test");
        assert_eq!(cache(&[&bashrc], "fn", || "new-value".to_string()), "test");
        let stored = std::fs::read_to_string(dir.join("thefuck-rs.json")).unwrap();
        assert!(stored.contains("\"value\":\"test\""), "{stored}");
        let past = std::time::SystemTime::now() - std::time::Duration::from_secs(3600);
        std::fs::File::options().write(true).open(&bashrc).unwrap().set_modified(past).unwrap();
        assert_eq!(cache(&[&bashrc], "fn", || "changed".to_string()), "changed");
    }

    #[test]
    fn test_get_valid_history_without_current() {
        mock_history(&["le cat", "fuck", "ls cat", "diff x", "nocommand x", "café ô"]);
        set_env("PATH", "/bins");
        os::with_hooks(|h| {
            h.listdir = Some(Rc::new(|_: &str| Ok(vec!["diff".into(), "ls".into(), "café".into()])));
            h.is_dir = Some(Rc::new(|_: &str| false));
        });
        for (script, result) in [
            ("le cat", vec!["ls cat", "diff x", "café ô"]),
            ("diff x", vec!["ls cat", "café ô"]),
            ("fuck", vec!["ls cat", "diff x", "café ô"]),
            ("cafe ô", vec!["ls cat", "diff x", "café ô"]),
        ] {
            assert_eq!(get_valid_history_without_current(&Command::new(script, "")), result);
        }
    }

    #[test]
    fn test_format_raw_script() {
        assert_eq!(format_raw_script(&["  ls".into(), "-la".into()]), "ls -la");
    }
}
