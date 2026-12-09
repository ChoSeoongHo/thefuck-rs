//! `thefuck --shell-logger`: logs shell output like `script -f` (POSIX only).
//!
//! Port of `thefuck/entrypoints/shell_logger.py` on top of CPython 3.11 `pty.fork`,
//! `pty._copy`, `tty.setraw` and `mmap` semantics.

use std::ffi::CString;
use std::os::unix::ffi::OsStrExt;
use std::sync::atomic::{AtomicBool, Ordering};

use crate::consts::{LOG_SIZE_IN_BYTES, LOG_SIZE_TO_CLEAN};
use crate::logs;
use crate::os;

const STDIN: i32 = 0;
const STDOUT: i32 = 1;
const STDERR: i32 = 2;

/// An `errno` raised by a system call (`OSError`).
#[derive(Debug, Clone, Copy)]
struct Errno(i32);

fn last_errno() -> Errno {
    Errno(std::io::Error::last_os_error().raw_os_error().unwrap_or(0))
}

fn os_error_message(e: Errno, filename: Option<&str>) -> String {
    let class = match e.0 {
        libc::ENOENT => "FileNotFoundError",
        libc::EACCES | libc::EPERM => "PermissionError",
        libc::EEXIST => "FileExistsError",
        libc::EISDIR => "IsADirectoryError",
        libc::ENOTDIR => "NotADirectoryError",
        libc::ECHILD => "ChildProcessError",
        libc::EPIPE => "BrokenPipeError",
        libc::EAGAIN => "BlockingIOError",
        libc::EINTR => "InterruptedError",
        _ => "OSError",
    };
    let text = std::io::Error::from_raw_os_error(e.0).to_string();
    let text = text.split(" (os error").next().unwrap_or(&text).to_string();
    match filename {
        Some(f) => format!("{class}: [Errno {}] {text}: '{f}'", e.0),
        None => format!("{class}: [Errno {}] {text}", e.0),
    }
}

fn raise(e: Errno) -> ! {
    panic!("{}", os_error_message(e, None))
}

static WINCH_PENDING: AtomicBool = AtomicBool::new(false);

extern "C" fn on_sigwinch(_: libc::c_int) {
    WINCH_PENDING.store(true, Ordering::Relaxed);
}

/// A shared writable mapping of the log file with `mmap.mmap` write/seek/move semantics.
struct LogBuffer {
    ptr: *mut u8,
    size: usize,
    pos: usize,
}

impl LogBuffer {
    /// `mmap.write`; `Err` stands for the `ValueError` raised when the data does not fit.
    fn write(&mut self, data: &[u8]) -> Result<(), ()> {
        if self.pos > self.size || self.size - self.pos < data.len() {
            return Err(());
        }
        // SAFETY: bounds were checked against the mapping size above.
        unsafe { std::ptr::copy_nonoverlapping(data.as_ptr(), self.ptr.add(self.pos), data.len()) };
        self.pos += data.len();
        Ok(())
    }

    fn seek(&mut self, pos: usize) {
        assert!(pos <= self.size, "ValueError: seek out of range");
        self.pos = pos;
    }

    fn move_(&mut self, dest: usize, src: usize, count: usize) {
        assert!(
            dest.checked_add(count).is_some_and(|e| e <= self.size)
                && src.checked_add(count).is_some_and(|e| e <= self.size),
            "ValueError: source, destination, or count out of range"
        );
        // SAFETY: bounds were checked against the mapping size above; `copy` handles overlap.
        unsafe { std::ptr::copy(self.ptr.add(src), self.ptr.add(dest), count) };
    }

    /// The `try: f.write(data) except ValueError: ...` part of `_read`.
    fn append(&mut self, data: &[u8]) {
        if self.write(data).is_err() {
            let position = LOG_SIZE_IN_BYTES - LOG_SIZE_TO_CLEAN;
            self.move_(0, LOG_SIZE_TO_CLEAN, position);
            self.seek(position);
            self.write(&vec![0u8; LOG_SIZE_TO_CLEAN]).unwrap_or_else(|()| panic!("ValueError: data out of range"));
            self.seek(position);
        }
    }
}

fn set_pty_size(master_fd: i32) -> Result<(), Errno> {
    let mut ws = libc::winsize { ws_row: 0, ws_col: 0, ws_xpixel: 0, ws_ypixel: 0 };
    // SAFETY: `ws` is a valid `winsize` for TIOCGWINSZ / TIOCSWINSZ.
    unsafe {
        if libc::ioctl(STDOUT, libc::TIOCGWINSZ, &mut ws) == -1 {
            return Err(last_errno());
        }
        if libc::ioctl(master_fd, libc::TIOCSWINSZ, &ws) == -1 {
            return Err(last_errno());
        }
    }
    Ok(())
}

/// Runs the Python-level `SIGWINCH` handler if the signal arrived.
fn run_pending_signals(master_fd: i32) -> Result<(), Errno> {
    if WINCH_PENDING.swap(false, Ordering::Relaxed) {
        set_pty_size(master_fd)?;
    }
    Ok(())
}

/// `os.read` / `os.write` / `os.waitpid` retry on `EINTR` after running signal handlers (PEP 475).
fn retry_eintr<T>(master_fd: i32, mut call: impl FnMut() -> Result<T, Errno>) -> Result<T, Errno> {
    loop {
        match call() {
            Err(Errno(libc::EINTR)) => run_pending_signals(master_fd)?,
            other => return other,
        }
    }
}

fn os_read(master_fd: i32, fd: i32, n: usize) -> Result<Vec<u8>, Errno> {
    let mut buf = vec![0u8; n];
    retry_eintr(master_fd, || {
        // SAFETY: `buf` is valid for `n` bytes.
        let r = unsafe { libc::read(fd, buf.as_mut_ptr().cast(), n) };
        if r < 0 { Err(last_errno()) } else { Ok(r as usize) }
    })
    .map(|r| {
        buf.truncate(r);
        buf
    })
}

fn os_write(master_fd: i32, fd: i32, data: &[u8]) -> Result<usize, Errno> {
    retry_eintr(master_fd, || {
        // SAFETY: `data` is valid for `data.len()` bytes.
        let r = unsafe { libc::write(fd, data.as_ptr().cast(), data.len()) };
        if r < 0 { Err(last_errno()) } else { Ok(r as usize) }
    })
}

/// `_read(f, fd)`.
fn read_master(f: &mut LogBuffer, master_fd: i32) -> Result<Vec<u8>, Errno> {
    let data = os_read(master_fd, master_fd, 1024)?;
    f.append(&data);
    Ok(data)
}

fn get_blocking(fd: i32) -> Result<bool, Errno> {
    // SAFETY: plain fcntl query.
    let flags = unsafe { libc::fcntl(fd, libc::F_GETFL) };
    if flags < 0 { Err(last_errno()) } else { Ok(flags & libc::O_NONBLOCK == 0) }
}

fn set_blocking(fd: i32, blocking: bool) -> Result<(), Errno> {
    // SAFETY: plain fcntl query/update.
    unsafe {
        let flags = libc::fcntl(fd, libc::F_GETFL);
        if flags < 0 {
            return Err(last_errno());
        }
        let new = if blocking { flags & !libc::O_NONBLOCK } else { flags | libc::O_NONBLOCK };
        if libc::fcntl(fd, libc::F_SETFL, new) < 0 {
            return Err(last_errno());
        }
    }
    Ok(())
}

/// `select.select(rfds, wfds, [])`; returns the ready subsets.
fn select(master_fd: i32, rfds: &[i32], wfds: &[i32]) -> Result<(Vec<i32>, Vec<i32>), Errno> {
    for &fd in rfds.iter().chain(wfds) {
        if fd >= libc::FD_SETSIZE as i32 {
            panic!("ValueError: filedescriptor out of range in select()");
        }
    }
    loop {
        // SAFETY: the fd sets are initialised with FD_ZERO and filled with in-range descriptors.
        let (r, rset, wset) = unsafe {
            let mut rset: libc::fd_set = std::mem::zeroed();
            let mut wset: libc::fd_set = std::mem::zeroed();
            libc::FD_ZERO(&mut rset);
            libc::FD_ZERO(&mut wset);
            let mut nfds = 0;
            for &fd in rfds {
                libc::FD_SET(fd, &mut rset);
                nfds = nfds.max(fd + 1);
            }
            for &fd in wfds {
                libc::FD_SET(fd, &mut wset);
                nfds = nfds.max(fd + 1);
            }
            let r = libc::select(nfds, &mut rset, &mut wset, std::ptr::null_mut(), std::ptr::null_mut());
            (r, rset, wset)
        };
        if r < 0 {
            let e = last_errno();
            if e.0 == libc::EINTR {
                run_pending_signals(master_fd)?;
                continue;
            }
            return Err(e);
        }
        // SAFETY: the sets were filled by `select` above.
        let ready = |fds: &[i32], set: &libc::fd_set| -> Vec<i32> {
            fds.iter().copied().filter(|&fd| unsafe { libc::FD_ISSET(fd, set) }).collect()
        };
        return Ok((ready(rfds, &rset), ready(wfds, &wset)));
    }
}

/// `pty._copy(master_fd, master_read, pty._read)`.
fn copy(master_fd: i32, log: &mut LogBuffer) -> Result<(), Errno> {
    if get_blocking(master_fd)? {
        set_blocking(master_fd, false)?;
        let result = copy_loop(master_fd, log);
        set_blocking(master_fd, true)?;
        return result;
    }
    copy_loop(master_fd, log)
}

fn copy_loop(master_fd: i32, log: &mut LogBuffer) -> Result<(), Errno> {
    const HIGH_WATERLEVEL: usize = 4096;
    let mut stdin_avail = master_fd != STDIN;
    let mut stdout_avail = master_fd != STDOUT;
    let mut i_buf: Vec<u8> = Vec::new();
    let mut o_buf: Vec<u8> = Vec::new();
    loop {
        run_pending_signals(master_fd)?;
        let mut rfds = Vec::new();
        let mut wfds = Vec::new();
        if stdin_avail && i_buf.len() < HIGH_WATERLEVEL {
            rfds.push(STDIN);
        }
        if stdout_avail && o_buf.len() < HIGH_WATERLEVEL {
            rfds.push(master_fd);
        }
        if stdout_avail && !o_buf.is_empty() {
            wfds.push(STDOUT);
        }
        if !i_buf.is_empty() {
            wfds.push(master_fd);
        }

        let (rfds, wfds) = select(master_fd, &rfds, &wfds)?;

        if wfds.contains(&STDOUT) {
            match os_write(master_fd, STDOUT, &o_buf) {
                Ok(n) => {
                    o_buf.drain(..n);
                }
                Err(_) => stdout_avail = false,
            }
        }

        if rfds.contains(&master_fd) {
            let data = read_master(log, master_fd).unwrap_or_default();
            if data.is_empty() {
                return Ok(());
            }
            o_buf.extend_from_slice(&data);
        }

        if wfds.contains(&master_fd) {
            let n = os_write(master_fd, master_fd, &i_buf)?;
            i_buf.drain(..n);
        }

        if stdin_avail && rfds.contains(&STDIN) {
            let data = os_read(master_fd, STDIN, 1024)?;
            if data.is_empty() {
                stdin_avail = false;
            } else {
                i_buf.extend_from_slice(&data);
            }
        }
    }
}

/// `pty.fork()`; returns `(pid, master_fd)` with `pid == 0` in the child.
fn pty_fork() -> (libc::pid_t, i32) {
    let mut master: libc::c_int = -1;
    // SAFETY: `master` is a valid out-pointer; the remaining arguments may be null.
    let pid = unsafe { libc::forkpty(&mut master, std::ptr::null_mut(), std::ptr::null(), std::ptr::null()) };
    if pid >= 0 {
        if pid == 0 {
            // SAFETY: plain syscall; fails with EPERM when forkpty already made us session leader.
            unsafe { libc::setsid() };
        }
        return (pid, master);
    }

    let (mut master_fd, mut slave_fd): (libc::c_int, libc::c_int) = (-1, -1);
    // SAFETY: valid out-pointers; the remaining arguments may be null.
    if unsafe { libc::openpty(&mut master_fd, &mut slave_fd, std::ptr::null_mut(), std::ptr::null(), std::ptr::null()) }
        == -1
    {
        raise(last_errno());
    }
    // SAFETY: plain fork; the child only performs fd plumbing before returning to the caller.
    let pid = unsafe { libc::fork() };
    if pid == -1 {
        raise(last_errno());
    }
    // SAFETY: descriptors were just created by `openpty`.
    unsafe {
        if pid == 0 {
            libc::setsid();
            libc::close(master_fd);
            libc::dup2(slave_fd, STDIN);
            libc::dup2(slave_fd, STDOUT);
            libc::dup2(slave_fd, STDERR);
            if slave_fd > STDERR {
                libc::close(slave_fd);
            }
            let name = libc::ttyname(STDOUT);
            if name.is_null() {
                raise(last_errno());
            }
            let tmp = libc::open(name, libc::O_RDWR | libc::O_CLOEXEC);
            if tmp == -1 {
                raise(last_errno());
            }
            libc::close(tmp);
        } else {
            libc::close(slave_fd);
        }
    }
    (pid, master_fd)
}

fn tcgetattr(fd: i32) -> Result<libc::termios, Errno> {
    // SAFETY: `t` is a valid out-pointer.
    unsafe {
        let mut t: libc::termios = std::mem::zeroed();
        if libc::tcgetattr(fd, &mut t) == -1 { Err(last_errno()) } else { Ok(t) }
    }
}

fn tcsetattr(fd: i32, t: &libc::termios) -> Result<(), Errno> {
    // SAFETY: `t` is a valid termios.
    if unsafe { libc::tcsetattr(fd, libc::TCSAFLUSH, t) } == -1 { Err(last_errno()) } else { Ok(()) }
}

/// Python 3.11 `tty.setraw`.
fn setraw(fd: i32) -> Result<(), Errno> {
    let mut mode = tcgetattr(fd)?;
    mode.c_iflag &= !(libc::BRKINT | libc::ICRNL | libc::INPCK | libc::ISTRIP | libc::IXON);
    mode.c_oflag &= !libc::OPOST;
    mode.c_cflag &= !(libc::CSIZE | libc::PARENB);
    mode.c_cflag |= libc::CS8;
    mode.c_lflag &= !(libc::ECHO | libc::ICANON | libc::IEXTEN | libc::ISIG);
    mode.c_cc[libc::VMIN] = 1;
    mode.c_cc[libc::VTIME] = 0;
    tcsetattr(fd, &mode)
}

fn spawn(shell: &str, log: &mut LogBuffer) -> i32 {
    let (pid, master_fd) = pty_fork();

    if pid == 0 {
        let c_shell = CString::new(shell).unwrap_or_else(|_| panic!("ValueError: embedded null byte"));
        // SAFETY: Python ignores SIGXFSZ at startup and `execlp` keeps it ignored in the shell.
        unsafe {
            libc::signal(libc::SIGXFSZ, libc::SIG_IGN);
            libc::execlp(c_shell.as_ptr(), c_shell.as_ptr(), std::ptr::null::<libc::c_char>());
        }
        raise(last_errno());
    }

    let saved = tcgetattr(STDIN).ok();
    let restore = match &saved {
        Some(_) => setraw(STDIN).is_ok(),
        None => false,
    };

    if let Err(e) = set_pty_size(master_fd) {
        raise(e);
    }
    // SAFETY: installs an async-signal-safe handler without SA_RESTART (like `signal.signal`).
    unsafe {
        let mut action: libc::sigaction = std::mem::zeroed();
        action.sa_sigaction = on_sigwinch as extern "C" fn(libc::c_int) as usize;
        libc::sigemptyset(&mut action.sa_mask);
        action.sa_flags = 0;
        if libc::sigaction(libc::SIGWINCH, &action, std::ptr::null_mut()) == -1 {
            raise(last_errno());
        }
    }

    if copy(master_fd, log).is_err()
        && restore
        && let Some(mode) = &saved
        && let Err(e) = tcsetattr(STDIN, mode)
    {
        panic!("termios.error: ({}, '{}')", e.0, os_error_message(e, None));
    }

    // SAFETY: closes the descriptor returned by forkpty.
    if unsafe { libc::close(master_fd) } == -1 {
        raise(last_errno());
    }
    let mut status: libc::c_int = 0;
    match retry_eintr(master_fd, || {
        // SAFETY: `status` is a valid out-pointer.
        if unsafe { libc::waitpid(pid, &mut status, 0) } == -1 { Err(last_errno()) } else { Ok(()) }
    }) {
        Ok(()) => status,
        Err(e) => raise(e),
    }
}

/// Logs shell output to `output`; returns the value passed to `sys.exit`
/// (the shell's raw wait status).
pub fn shell_logger(output: &str) -> i32 {
    let shell = os::environ_get("SHELL").unwrap_or_default();
    if shell.is_empty() {
        logs::warn("Shell logger doesn't support your platform.");
        return 1;
    }

    let path = CString::new(os::resolve(output).as_os_str().as_bytes())
        .unwrap_or_else(|_| panic!("ValueError: embedded null byte"));
    // SAFETY: `path` is a valid C string.
    let fd =
        unsafe { libc::open(path.as_ptr(), libc::O_CREAT | libc::O_TRUNC | libc::O_RDWR | libc::O_CLOEXEC, 0o777) };
    if fd == -1 {
        panic!("{}", os_error_message(last_errno(), Some(output)));
    }
    let zeros = vec![0u8; LOG_SIZE_IN_BYTES];
    // SAFETY: `zeros` is valid for its length.
    if unsafe { libc::write(fd, zeros.as_ptr().cast(), zeros.len()) } == -1 {
        raise(last_errno());
    }
    // SAFETY: maps the freshly extended log file.
    let ptr = unsafe { libc::mmap(std::ptr::null_mut(), LOG_SIZE_IN_BYTES, libc::PROT_WRITE, libc::MAP_SHARED, fd, 0) };
    if ptr == libc::MAP_FAILED {
        raise(last_errno());
    }
    let mut log = LogBuffer { ptr: ptr.cast(), size: LOG_SIZE_IN_BYTES, pos: 0 };
    spawn(&shell, &mut log)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::*;

    fn buffer(size: usize) -> (Vec<u8>, LogBuffer) {
        let mut backing = vec![0u8; size];
        let log = LogBuffer { ptr: backing.as_mut_ptr(), size, pos: 0 };
        (backing, log)
    }

    #[test]
    fn write_advances_and_rejects_overflow() {
        let (backing, mut log) = buffer(8);
        assert!(log.write(b"abc").is_ok());
        assert!(log.write(b"defgh").is_ok());
        assert!(log.write(b"x").is_err());
        assert_eq!(&backing[..], b"abcdefgh");
    }

    #[test]
    fn overflow_moves_tail_and_clears() {
        let (backing, mut log) = buffer(LOG_SIZE_IN_BYTES);
        let chunk = [b'a'; 1024];
        let mut filled = 0;
        while filled + chunk.len() <= LOG_SIZE_IN_BYTES {
            log.append(&chunk);
            filled += chunk.len();
        }
        assert_eq!(log.pos, LOG_SIZE_IN_BYTES);
        log.append(b"new");
        let position = LOG_SIZE_IN_BYTES - LOG_SIZE_TO_CLEAN;
        assert_eq!(log.pos, position);
        assert!(backing[..position].iter().all(|&b| b == b'a'));
        assert!(backing[position..].iter().all(|&b| b == 0));
        log.append(b"xyz");
        assert_eq!(&backing[position..position + 3], b"xyz");
    }

    #[test]
    fn missing_shell_warns_and_returns_one() {
        capture();
        set_env("SHELL", "");
        assert_eq!(shell_logger("/tmp/unused-log"), 1);
        let (_, err) = capture();
        assert!(err.contains("Shell logger doesn't support your platform."));
    }

    #[test]
    fn errno_messages_follow_python() {
        assert_eq!(
            os_error_message(Errno(libc::ENOENT), Some("/x/y")),
            "FileNotFoundError: [Errno 2] No such file or directory: '/x/y'"
        );
    }
}
