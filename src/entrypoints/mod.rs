//! Command line entry points (`thefuck/entrypoints`).

pub mod alias;
pub mod fix_command;
pub mod main;
pub mod not_configured;
#[cfg(unix)]
pub mod shell_logger;

/// Runs an entry point like the Python interpreter would: an uncaught
/// exception prints a traceback and exits with status 1.
pub fn run(entry: impl FnOnce() -> i32) -> i32 {
    crate::exc::install_hook();
    let code = match crate::exc::catch(entry) {
        Ok(code) => code,
        Err(e) => {
            crate::output::stderr(&e.trace());
            1
        }
    };
    crate::output::reset_all();
    code
}
