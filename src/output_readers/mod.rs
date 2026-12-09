//! Ways to obtain the output of the command being fixed (`thefuck/output_readers`).

pub mod read_log;
pub mod rerun;
pub mod shell_logger;

use crate::conf::settings;

/// Gets the output of the script; `None` when it couldn't be obtained.
pub fn get_output(script: &str, expanded: &str) -> Option<String> {
    if shell_logger::is_available() {
        return shell_logger::get_output(script);
    }
    if settings().borrow().instant_mode() { read_log::get_output(script) } else { rerun::get_output(script, expanded) }
}
