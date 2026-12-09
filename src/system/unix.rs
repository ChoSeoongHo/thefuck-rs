use crate::consts::{Key, key_mapping};
use crate::output::Stream;

/// Reads one character from stdin in raw mode (`getch`).
fn getch() -> String {
    // SAFETY: plain termios calls on the process' stdin descriptor.
    unsafe {
        let fd = libc::STDIN_FILENO;
        let mut old: libc::termios = std::mem::zeroed();
        if libc::tcgetattr(fd, &mut old) != 0 {
            let err = std::io::Error::last_os_error();
            panic!("termios.error: ({}, '{}')", err.raw_os_error().unwrap_or(0), errno_text(&err));
        }
        // tty.setraw (Python 3.11)
        let mut raw = old;
        raw.c_iflag &= !(libc::BRKINT | libc::ICRNL | libc::INPCK | libc::ISTRIP | libc::IXON);
        raw.c_oflag &= !libc::OPOST;
        raw.c_cflag &= !(libc::CSIZE | libc::PARENB);
        raw.c_cflag |= libc::CS8;
        raw.c_lflag &= !(libc::ECHO | libc::ICANON | libc::IEXTEN | libc::ISIG);
        raw.c_cc[libc::VMIN] = 1;
        raw.c_cc[libc::VTIME] = 0;
        libc::tcsetattr(fd, libc::TCSAFLUSH, &raw);
        let ch = read_char(fd);
        libc::tcsetattr(fd, libc::TCSADRAIN, &old);
        ch
    }
}

fn errno_text(err: &std::io::Error) -> String {
    let text = err.to_string();
    match text.find(" (os error") {
        Some(i) => text[..i].to_string(),
        None => text,
    }
}

thread_local! {
    /// Bytes read from stdin but not consumed yet (the buffer of `sys.stdin`).
    static PENDING: std::cell::RefCell<Vec<u8>> = const { std::cell::RefCell::new(Vec::new()) };
}

/// `sys.stdin.read(1)`: like Python's buffered text stdin, one `read` takes
/// everything available (up to 8192 bytes), so the rest of an escape sequence
/// survives the input flush of the next `getch`. Empty string on EOF.
unsafe fn read_char(fd: libc::c_int) -> String {
    PENDING.with(|pending| {
        let mut pending = pending.borrow_mut();
        loop {
            let complete = match std::str::from_utf8(&pending) {
                Ok(text) => text.chars().next().map(char::len_utf8),
                Err(e) if e.valid_up_to() > 0 => std::str::from_utf8(&pending[..e.valid_up_to()])
                    .ok()
                    .and_then(|t| t.chars().next())
                    .map(char::len_utf8),
                Err(e) => e.error_len(),
            };
            if let Some(len) = complete {
                let ch: Vec<u8> = pending.drain(..len).collect();
                return String::from_utf8_lossy(&ch).into_owned();
            }
            let mut chunk = [0u8; 8192];
            // SAFETY: reading into a valid buffer of the given length.
            let n = unsafe { libc::read(fd, chunk.as_mut_ptr().cast(), chunk.len()) };
            if n <= 0 {
                let rest: Vec<u8> = pending.drain(..).collect();
                return String::from_utf8_lossy(&rest).into_owned();
            }
            pending.extend_from_slice(&chunk[..n as usize]);
        }
    })
}

pub fn get_key() -> Key {
    let ch = getch();
    if let Some(key) = key_mapping(&ch) {
        return key;
    } else if ch == "\u{1b}" {
        let next_ch = getch();
        if next_ch == "[" {
            let last_ch = getch();
            if last_ch == "A" {
                return Key::Up;
            } else if last_ch == "B" {
                return Key::Down;
            }
        }
    }
    Key::Char(ch)
}

/// `distutils.spawn.find_executable(executable)`
fn find_executable(executable: &str) -> Option<String> {
    if crate::os::is_file(executable) {
        return Some(executable.to_string());
    }
    let path = crate::os::environ_get("PATH").unwrap_or_else(|| "/bin:/usr/bin".to_string());
    if path.is_empty() {
        return None;
    }
    path.split(':').map(|p| crate::pypath::join(p, &[executable])).find(|f| crate::os::is_file(f))
}

pub fn open_command(arg: &str) -> String {
    if find_executable("xdg-open").is_some() {
        return format!("xdg-open {arg}");
    }
    format!("open {arg}")
}

/// colorama on POSIX: ANSI passes through only to a terminal.
pub fn prepare_terminal_stream(stream: Stream) -> bool {
    let fd = match stream {
        Stream::Stdout => libc::STDOUT_FILENO,
        Stream::Stderr => libc::STDERR_FILENO,
    };
    // SAFETY: isatty only inspects the descriptor.
    unsafe { libc::isatty(fd) == 1 }
}

/// `os.get_terminal_size(sys.__stdout__.fileno()).columns`
pub fn terminal_columns() -> Option<usize> {
    // SAFETY: TIOCGWINSZ fills the provided winsize structure.
    unsafe {
        let mut size: libc::winsize = std::mem::zeroed();
        if libc::ioctl(libc::STDOUT_FILENO, libc::TIOCGWINSZ, &mut size) == 0 {
            Some(size.ws_col as usize)
        } else {
            None
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn read_char_buffers_the_rest_of_a_read() {
        let mut fds = [0; 2];
        // SAFETY: pipe fills the two descriptors; they are closed below.
        unsafe {
            assert_eq!(libc::pipe(fds.as_mut_ptr()), 0);
            let write =
                |data: &[u8]| assert_eq!(libc::write(fds[1], data.as_ptr().cast(), data.len()), data.len() as isize);
            write(b"\x1b[B");
            assert_eq!(read_char(fds[0]), "\u{1b}");
            write("é".as_bytes());
            assert_eq!(read_char(fds[0]), "[");
            assert_eq!(read_char(fds[0]), "B");
            assert_eq!(read_char(fds[0]), "é");
            libc::close(fds[1]);
            assert_eq!(read_char(fds[0]), "");
            libc::close(fds[0]);
        }
    }
}
