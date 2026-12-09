//! Platform specific terminal and process helpers (`thefuck/system`).

#[cfg(unix)]
mod unix;
#[cfg(windows)]
mod win32;

#[cfg(unix)]
pub use unix::{get_key, open_command, prepare_terminal_stream, terminal_columns};
#[cfg(windows)]
pub use win32::{get_key, open_command, prepare_terminal_stream, terminal_columns};

/// `init_output()` (colorama/win_unicode_console initialisation).
pub fn init_output() {
    crate::output::init_streams();
}

/// `shutil.get_terminal_size().columns` (the `COLUMNS` variable, then the
/// terminal attached to stdout, then 80).
pub fn get_terminal_columns() -> usize {
    let from_env = crate::os::environ_get("COLUMNS").and_then(|c| crate::pystr::parse_int(&c)).unwrap_or(0);
    if from_env > 0 {
        return from_env as usize;
    }
    terminal_columns().filter(|c| *c > 0).unwrap_or(80)
}
