//! stdout/stderr writers.
//!
//! Mirrors `colorama.init()`: ANSI sequences are stripped from a stream that is
//! not a terminal. Unit tests capture everything in a thread-local buffer
//! (the equivalent of pytest's `capsys`).

use std::cell::RefCell;
use std::io::Write;
use std::sync::OnceLock;

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Stream {
    Stdout,
    Stderr,
}

thread_local! {
    static CAPTURE: RefCell<Option<(String, String)>> = RefCell::new(if cfg!(test) { Some(Default::default()) } else { None });
}

static STRIP_STDOUT: OnceLock<bool> = OnceLock::new();
static STRIP_STDERR: OnceLock<bool> = OnceLock::new();

/// Decides per stream whether ANSI sequences must be stripped (colorama's `strip`).
pub fn init_streams() {
    STRIP_STDOUT.get_or_init(|| !crate::system::prepare_terminal_stream(Stream::Stdout));
    STRIP_STDERR.get_or_init(|| !crate::system::prepare_terminal_stream(Stream::Stderr));
}

fn should_strip(stream: Stream) -> bool {
    init_streams();
    match stream {
        Stream::Stdout => *STRIP_STDOUT.get().expect("initialised"),
        Stream::Stderr => *STRIP_STDERR.get().expect("initialised"),
    }
}

/// Removes CSI and OSC sequences like colorama's `AnsiToWin32` in strip mode.
pub fn strip_ansi(text: &str) -> String {
    let csi = crate::pyre::sub("\u{01}?\u{1b}\\[((?:\\d|;)*)([a-zA-Z])\u{02}?", "", text);
    crate::pyre::sub("\u{01}?\u{1b}\\]([^\u{07}]*)(\u{07})\u{02}?", "", &csi)
}

pub fn write(stream: Stream, text: &str) {
    let captured = CAPTURE.with(|c| {
        let mut c = c.borrow_mut();
        match c.as_mut() {
            Some((out, err)) => {
                match stream {
                    Stream::Stdout => out.push_str(text),
                    Stream::Stderr => err.push_str(text),
                }
                true
            }
            None => false,
        }
    });
    if captured {
        return;
    }
    let text = if should_strip(stream) { strip_ansi(text) } else { text.to_string() };
    // Python's text-mode stdio writes `os.linesep` for "\n" on Windows.
    #[cfg(windows)]
    let text = text.replace('\n', "\r\n");
    let _ = match stream {
        Stream::Stdout => {
            let mut out = std::io::stdout().lock();
            out.write_all(text.as_bytes()).and_then(|_| out.flush())
        }
        Stream::Stderr => {
            let mut err = std::io::stderr().lock();
            err.write_all(text.as_bytes()).and_then(|_| err.flush())
        }
    };
}

/// colorama's `atexit` handler: a terminal stdout gets a final attribute reset.
pub fn reset_all() {
    if CAPTURE.with(|c| c.borrow().is_some()) || should_strip(Stream::Stdout) {
        return;
    }
    write(Stream::Stdout, "\u{1b}[0m");
}

/// `sys.stderr.write(text)`
pub fn stderr(text: &str) {
    write(Stream::Stderr, text);
}

/// `sys.stdout.write(text)`
pub fn stdout(text: &str) {
    write(Stream::Stdout, text);
}

/// `print(text)`
pub fn println(text: &str) {
    write(Stream::Stdout, &format!("{text}\n"));
}

/// Starts capturing output of the current thread.
pub fn capture_start() {
    CAPTURE.with(|c| *c.borrow_mut() = Some(Default::default()));
}

/// Returns and clears captured `(stdout, stderr)` (pytest's `capsys.readouterr()`).
pub fn capture_take() -> (String, String) {
    CAPTURE.with(|c| c.borrow_mut().as_mut().map(std::mem::take).unwrap_or_default())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn strips_like_colorama() {
        assert_eq!(strip_ansi("\u{1b}[1m\u{1b}[1K\rls\u{1b}[0m \u{1b}]0;title\u{07}x"), "\rls x");
    }

    #[test]
    fn captures_in_tests() {
        capture_take();
        stderr("a");
        stdout("b");
        println("c");
        assert_eq!(capture_take(), ("bc\n".to_string(), "a".to_string()));
    }
}
