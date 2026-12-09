use crate::consts::{Key, key_mapping};
use crate::output::Stream;
use windows_sys::Win32::System::Console::{
    ENABLE_PROCESSED_OUTPUT, ENABLE_VIRTUAL_TERMINAL_PROCESSING, GetConsoleMode, GetStdHandle, STD_ERROR_HANDLE,
    STD_OUTPUT_HANDLE, SetConsoleMode,
};

unsafe extern "C" {
    fn _getwch() -> u32;
}

fn getwch() -> String {
    // SAFETY: CRT console input routine without arguments.
    let code = unsafe { _getwch() } & 0xFFFF;
    char::from_u32(code).map(String::from).unwrap_or_else(|| char::REPLACEMENT_CHARACTER.to_string())
}

pub fn get_key() -> Key {
    let mut ch = getwch();
    if ch == "\u{0}" || ch == "\u{e0}" {
        ch = getwch();
    }
    if let Some(key) = key_mapping(&ch) {
        return key;
    }
    if ch == "H" {
        return Key::Up;
    }
    if ch == "P" {
        return Key::Down;
    }
    Key::Char(ch)
}

pub fn open_command(arg: &str) -> String {
    format!("cmd /c start {arg}")
}

/// colorama on Windows: ANSI is rendered on a console (here through virtual
/// terminal processing) and stripped elsewhere.
pub fn prepare_terminal_stream(stream: Stream) -> bool {
    let id = match stream {
        Stream::Stdout => STD_OUTPUT_HANDLE,
        Stream::Stderr => STD_ERROR_HANDLE,
    };
    // SAFETY: console API calls on the process' standard handle.
    unsafe {
        let handle = GetStdHandle(id);
        let mut mode = 0u32;
        if GetConsoleMode(handle, &mut mode) == 0 {
            return false;
        }
        if mode & ENABLE_VIRTUAL_TERMINAL_PROCESSING != 0 {
            return true;
        }
        SetConsoleMode(handle, mode | ENABLE_PROCESSED_OUTPUT | ENABLE_VIRTUAL_TERMINAL_PROCESSING) != 0
    }
}

/// `os.get_terminal_size(sys.__stdout__.fileno()).columns`
pub fn terminal_columns() -> Option<usize> {
    use windows_sys::Win32::System::Console::{CONSOLE_SCREEN_BUFFER_INFO, GetConsoleScreenBufferInfo};
    // SAFETY: the buffer info structure is fully written on success.
    unsafe {
        let handle = GetStdHandle(STD_OUTPUT_HANDLE);
        let mut info: CONSOLE_SCREEN_BUFFER_INFO = std::mem::zeroed();
        if GetConsoleScreenBufferInfo(handle, &mut info) == 0 {
            return None;
        }
        Some((info.srWindow.Right - info.srWindow.Left + 1).max(0) as usize)
    }
}
