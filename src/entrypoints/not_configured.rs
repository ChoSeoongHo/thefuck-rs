//! Shows how to configure the alias on a first run and configures it
//! automatically on a second one (`thefuck_firstuse` / `fuck`).

use std::cell::RefCell;

use crate::conf;
use crate::consts::CONFIGURATION_TIMEOUT;
use crate::logs;
use crate::os;
use crate::pyvalue::float_repr;
use crate::shells::{ShellConfiguration, shell};

thread_local! {
    static TRACKER_PATH: RefCell<Option<String>> = const { RefCell::new(None) };
    static SHELL_PID: RefCell<Option<u32>> = const { RefCell::new(None) };
}

fn get_shell_pid() -> u32 {
    if let Some(pid) = SHELL_PID.with(|p| *p.borrow()) {
        return pid;
    }
    os::parent_pid().unwrap_or_else(|| panic!("AttributeError: 'NoneType' object has no attribute 'pid'"))
}

fn get_not_configured_usage_tracker_path() -> String {
    if let Some(path) = TRACKER_PATH.with(|p| p.borrow().clone()) {
        return path;
    }
    conf::path_str(&[&os::gettempdir(), &format!("thefuck.last_not_configured_run_{}", os::getuser())])
}

fn now() -> f64 {
    std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_secs_f64()).unwrap_or(0.0)
}

fn record_first_run() {
    let info = format!("{{\"pid\": {}, \"time\": {}}}", get_shell_pid(), float_repr(now()));
    let path = get_not_configured_usage_tracker_path();
    os::write_string(&path, &info).unwrap_or_else(|e| panic!("OSError: {e}: '{path}'"));
}

fn get_previous_command() -> Option<String> {
    shell().get_history().last().cloned()
}

fn json_number(value: &serde_json::Value) -> Option<f64> {
    match value {
        serde_json::Value::Number(n) => n.as_f64(),
        serde_json::Value::Bool(b) => Some(f64::from(u8::from(*b))),
        _ => None,
    }
}

fn is_second_run() -> bool {
    let tracker_path = get_not_configured_usage_tracker_path();
    if !os::exists(&tracker_path) {
        return false;
    }
    let current_pid = get_shell_pid();
    let content = os::read_bytes(&tracker_path).unwrap_or_else(|e| panic!("OSError: {e}: '{tracker_path}'"));
    let Some(info) = std::str::from_utf8(&content).ok().and_then(|s| serde_json::from_str::<serde_json::Value>(s).ok())
    else {
        return false;
    };
    let Some(info) = info.as_object() else { return false };
    if info.get("pid").and_then(json_number) != Some(f64::from(current_pid)) {
        return false;
    }
    if get_previous_command().as_deref() == Some("fuck") {
        return true;
    }
    let time = match info.get("time") {
        None => 0.0,
        Some(value) => json_number(value).unwrap_or_else(|| {
            panic!("TypeError: unsupported operand type(s) for -: 'float' and '{}'", json_type(value))
        }),
    };
    now() - time < CONFIGURATION_TIMEOUT
}

fn json_type(value: &serde_json::Value) -> &'static str {
    match value {
        serde_json::Value::Null => "NoneType",
        serde_json::Value::String(_) => "str",
        serde_json::Value::Array(_) => "list",
        serde_json::Value::Object(_) => "dict",
        _ => "float",
    }
}

fn is_already_configured(configuration_details: &ShellConfiguration) -> bool {
    let path = os::expanduser(&configuration_details.path);
    let content = os::read_to_string(&path).unwrap_or_else(|e| panic!("OSError: {e}: '{path}'"));
    content.contains(&configuration_details.content)
}

fn configure(configuration_details: &ShellConfiguration) {
    let path = os::expanduser(&configuration_details.path);
    os::append_string(&path, &format!("\n{}\n", configuration_details.content))
        .unwrap_or_else(|e| panic!("OSError: {e}: '{path}'"));
}

/// Shows how to configure the alias on a first run and configures it on a second.
pub fn main() -> i32 {
    conf::init(None);
    let configuration_details = shell().how_to_configure();
    if let Some(details) = configuration_details.as_ref().filter(|d| d.can_configure_automatically) {
        if is_already_configured(details) {
            logs::already_configured(details);
            return 0;
        } else if is_second_run() {
            configure(details);
            logs::configured_successfully(details);
            return 0;
        } else {
            record_first_run();
        }
    }
    logs::how_to_configure_alias(configuration_details.as_ref());
    0
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::*;
    use std::rc::Rc;

    struct Fixture {
        dir: TempDir,
        config: String,
    }

    fn setup(history: &[&str], can_configure_automatically: bool) -> Fixture {
        let dir = TempDir::new();
        set_env("XDG_CONFIG_HOME", &dir.join("config"));
        set_env("HOME", &dir.path());
        set_env("USERPROFILE", &dir.path());
        let config = dir.join(".bashrc");
        std::fs::write(&config, "").unwrap();
        TRACKER_PATH.with(|p| *p.borrow_mut() = Some(dir.join("tracker")));
        SHELL_PID.with(|p| *p.borrow_mut() = Some(12));
        let details = ShellConfiguration {
            content: "eval $(thefuck --alias)".into(),
            path: config.clone(),
            reload: "bash".into(),
            can_configure_automatically,
        };
        set_shell_rc(Rc::new(MockShell::generic().history(history).how_to_configure(Some(details))));
        no_colors();
        capture();
        Fixture { dir, config }
    }

    fn change_tracker(f: &Fixture, pid: u32) {
        std::fs::write(f.dir.join("tracker"), format!("{{\"pid\": {pid}, \"time\": 0}}")).unwrap();
    }

    fn tracker_pid(f: &Fixture) -> i64 {
        let v: serde_json::Value =
            serde_json::from_str(&std::fs::read_to_string(f.dir.join("tracker")).unwrap()).unwrap();
        v["pid"].as_i64().unwrap()
    }

    #[test]
    fn test_for_generic_shell() {
        let _f = setup(&[], true);
        set_shell_rc(Rc::new(MockShell::generic().how_to_configure(None)));
        main();
        assert!(capture().0.starts_with("Seems like fuck alias isn't configured!\nMore details"));
    }

    #[test]
    fn test_on_first_run() {
        let f = setup(&[], true);
        main();
        assert_eq!(tracker_pid(&f), 12);
        assert!(capture().0.contains("Or run fuck a second time to configure it automatically."));
    }

    #[test]
    fn test_on_run_after_other_commands() {
        let f = setup(&["fuck", "ls"], true);
        change_tracker(&f, 12);
        main();
        assert!(capture().0.starts_with("Seems like fuck alias isn't configured!"));
    }

    #[test]
    fn test_on_first_run_from_current_shell() {
        let f = setup(&["fuck"], true);
        main();
        assert_eq!(tracker_pid(&f), 12);
        assert!(capture().0.starts_with("Seems like fuck alias isn't configured!"));
    }

    #[test]
    fn test_when_cant_configure_automatically() {
        let _f = setup(&[], false);
        main();
        let out = capture().0;
        assert!(out.starts_with("Seems like fuck alias isn't configured!"));
        assert!(!out.contains("Or run fuck a second time"));
    }

    #[test]
    fn test_when_already_configured() {
        let f = setup(&["fuck"], true);
        change_tracker(&f, 12);
        std::fs::write(&f.config, "eval $(thefuck --alias)").unwrap();
        main();
        assert!(capture().0.starts_with("Seems like fuck alias already configured!"));
    }

    #[test]
    fn test_when_successfully_configured() {
        let f = setup(&["fuck"], true);
        change_tracker(&f, 12);
        main();
        assert_eq!(std::fs::read_to_string(&f.config).unwrap(), "\neval $(thefuck --alias)\n");
        assert!(capture().0.starts_with("fuck alias configured successfully!"));
    }

    #[test]
    fn second_run_within_timeout() {
        let f = setup(&["ls"], true);
        std::fs::write(f.dir.join("tracker"), format!("{{\"pid\": 12, \"time\": {}}}", float_repr(now()))).unwrap();
        main();
        assert!(capture().0.starts_with("fuck alias configured successfully!"));
    }
}
