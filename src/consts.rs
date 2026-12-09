//! Constants from `thefuck/const.py`.

use crate::pyvalue::PyValue;

pub const VERSION: &str = "3.32";

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Key {
    Up,
    Down,
    CtrlC,
    CtrlN,
    CtrlP,
    Char(String),
}

impl Key {
    pub fn ch(c: &str) -> Key {
        Key::Char(c.to_string())
    }
}

/// `KEY_MAPPING`
pub fn key_mapping(ch: &str) -> Option<Key> {
    match ch {
        "\u{0e}" => Some(Key::CtrlN),
        "\u{03}" => Some(Key::CtrlC),
        "\u{10}" => Some(Key::CtrlP),
        _ => None,
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Action {
    Select,
    Abort,
    Previous,
    Next,
}

pub const ALL_ENABLED_REPR: &str = "<const: All rules enabled>";
pub const DEFAULT_PRIORITY: i64 = 1000;

/// `DEFAULT_SETTINGS`, in definition order.
pub fn default_settings() -> Vec<(&'static str, PyValue)> {
    use PyValue::*;
    let strs = |items: &[&str]| List(items.iter().map(|s| Str(s.to_string())).collect());
    vec![
        ("rules", List(vec![AllEnabled])),
        ("exclude_rules", List(vec![])),
        ("wait_command", Int(3)),
        ("require_confirmation", Bool(true)),
        ("no_colors", Bool(false)),
        ("debug", Bool(false)),
        ("priority", Dict(vec![])),
        ("history_limit", None),
        ("alter_history", Bool(true)),
        ("wait_slow_command", Int(15)),
        ("slow_commands", strs(&["lein", "react-native", "gradle", "./gradlew", "vagrant"])),
        ("repeat", Bool(false)),
        ("instant_mode", Bool(false)),
        ("num_close_matches", Int(3)),
        (
            "env",
            Dict(vec![
                (Str("LC_ALL".into()), Str("C".into())),
                (Str("LANG".into()), Str("C".into())),
                (Str("GIT_TRACE".into()), Str("1".into())),
            ]),
        ),
        ("excluded_search_path_prefixes", List(vec![])),
    ]
}

/// `ENV_TO_ATTR`
pub const ENV_TO_ATTR: &[(&str, &str)] = &[
    ("THEFUCK_RULES", "rules"),
    ("THEFUCK_EXCLUDE_RULES", "exclude_rules"),
    ("THEFUCK_WAIT_COMMAND", "wait_command"),
    ("THEFUCK_REQUIRE_CONFIRMATION", "require_confirmation"),
    ("THEFUCK_NO_COLORS", "no_colors"),
    ("THEFUCK_DEBUG", "debug"),
    ("THEFUCK_PRIORITY", "priority"),
    ("THEFUCK_HISTORY_LIMIT", "history_limit"),
    ("THEFUCK_ALTER_HISTORY", "alter_history"),
    ("THEFUCK_WAIT_SLOW_COMMAND", "wait_slow_command"),
    ("THEFUCK_SLOW_COMMANDS", "slow_commands"),
    ("THEFUCK_REPEAT", "repeat"),
    ("THEFUCK_INSTANT_MODE", "instant_mode"),
    ("THEFUCK_NUM_CLOSE_MATCHES", "num_close_matches"),
    ("THEFUCK_EXCLUDED_SEARCH_PATH_PREFIXES", "excluded_search_path_prefixes"),
];

pub const SETTINGS_HEADER: &str = "# The Fuck settings file
#
# The rules are defined as in the example bellow:
#
# rules = ['cd_parent', 'git_push', 'python_command', 'sudo']
#
# The default values are as follows. Uncomment and change to fit your needs.
# See https://github.com/nvbn/thefuck#settings for more information.
#

";

pub const ARGUMENT_PLACEHOLDER: &str = "THEFUCK_ARGUMENT_PLACEHOLDER";
pub const CONFIGURATION_TIMEOUT: f64 = 60.0;
pub const USER_COMMAND_MARK: &str = "\u{200B}\u{200B}\u{200B}\u{200B}\u{200B}\u{200B}\u{200B}\u{200B}\u{200B}\u{200B}";
pub const LOG_SIZE_IN_BYTES: usize = 1024 * 1024;
pub const LOG_SIZE_TO_CLEAN: usize = 10 * 1024;
pub const DIFF_WITH_ALIAS: f64 = 0.5;
pub const SHELL_LOGGER_SOCKET_ENV: &str = "SHELL_LOGGER_SOCKET";
pub const SHELL_LOGGER_LIMIT: usize = 5;
