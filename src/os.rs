//! Process environment, filesystem, subprocess and `which` access.
//!
//! Every operation that the original test suite mocks (`os.environ`,
//! `os.path.isfile`, `subprocess.Popen`, `which`, the current directory, ...)
//! goes through a thread-local hook so tests can replace it without touching
//! process-wide state. Production code never installs hooks.

use std::cell::RefCell;
use std::io::{self, Read};
use std::process::{Command as StdCommand, Stdio as StdStdio};
use std::rc::Rc;
use std::time::{Duration, Instant};

use crate::pypath;
use crate::pystr;

pub type WhichHook = Rc<dyn Fn(&str) -> Option<String>>;
pub type RunHook = Rc<dyn Fn(&ProcSpec) -> io::Result<ProcOutput>>;
pub type RunTimeoutHook = Rc<dyn Fn(&str, &[(String, String)], f64) -> io::Result<Option<Vec<u8>>>>;
pub type PathPredicate = Rc<dyn Fn(&str) -> bool>;
pub type ListDirHook = Rc<dyn Fn(&str) -> io::Result<Vec<String>>>;

#[derive(Default, Clone)]
pub struct Hooks {
    /// Replaces `os.environ` entirely (tests start with `{'PATH': ...}` like conftest).
    pub env: Option<Vec<(String, String)>>,
    pub cwd: Option<String>,
    pub which: Option<WhichHook>,
    pub run: Option<RunHook>,
    pub run_timeout: Option<RunTimeoutHook>,
    pub is_file: Option<PathPredicate>,
    pub is_dir: Option<PathPredicate>,
    pub exists: Option<PathPredicate>,
    pub access_x: Option<PathPredicate>,
    pub listdir: Option<ListDirHook>,
}

fn initial_hooks() -> Hooks {
    if cfg!(test) {
        Hooks { env: Some(vec![("PATH".into(), std::env::var("PATH").unwrap_or_default())]), ..Default::default() }
    } else {
        Hooks::default()
    }
}

thread_local! {
    static HOOKS: RefCell<Hooks> = RefCell::new(initial_hooks());
}

pub fn with_hooks<R>(f: impl FnOnce(&mut Hooks) -> R) -> R {
    HOOKS.with(|h| f(&mut h.borrow_mut()))
}

fn hook<T: Clone>(f: impl FnOnce(&Hooks) -> Option<T>) -> Option<T> {
    HOOKS.with(|h| f(&h.borrow()))
}

// ---------------------------------------------------------------------------
// environment
// ---------------------------------------------------------------------------

/// `dict(os.environ)` in insertion order.
pub fn environ() -> Vec<(String, String)> {
    hook(|h| h.env.clone()).unwrap_or_else(|| {
        std::env::vars_os()
            .map(|(k, v)| {
                let key = k.to_string_lossy().into_owned();
                // Python's os.environ upper-cases every key on Windows.
                let key = if cfg!(windows) { key.to_uppercase() } else { key };
                (key, v.to_string_lossy().into_owned())
            })
            .collect()
    })
}

/// `os.environ.get(key)`
pub fn environ_get(key: &str) -> Option<String> {
    match hook(|h| h.env.clone()) {
        Some(env) => env.into_iter().rev().find(|(k, _)| env_key_eq(k, key)).map(|(_, v)| v),
        None => std::env::var_os(key).map(|v| v.to_string_lossy().into_owned()),
    }
}

fn env_key_eq(a: &str, b: &str) -> bool {
    if cfg!(windows) { a.eq_ignore_ascii_case(b) } else { a == b }
}

/// `key in os.environ`
pub fn environ_contains(key: &str) -> bool {
    environ_get(key).is_some()
}

// ---------------------------------------------------------------------------
// filesystem
// ---------------------------------------------------------------------------

/// `os.getcwd()`
pub fn getcwd() -> String {
    hook(|h| h.cwd.clone())
        .unwrap_or_else(|| std::env::current_dir().map(|p| p.to_string_lossy().into_owned()).unwrap_or_default())
}

/// Resolves a path the way the OS would relative to [`getcwd`].
pub fn resolve(path: &str) -> std::path::PathBuf {
    if pypath::isabs(path) || hook(|h| h.cwd.clone()).is_none() {
        std::path::PathBuf::from(path)
    } else {
        std::path::PathBuf::from(pypath::join(&getcwd(), &[path]))
    }
}

/// `os.path.isfile(path)`
pub fn is_file(path: &str) -> bool {
    match hook(|h| h.is_file.clone()) {
        Some(f) => f(path),
        None => std::fs::metadata(resolve(path)).map(|m| m.is_file()).unwrap_or(false),
    }
}

/// `os.path.isdir(path)`
pub fn is_dir(path: &str) -> bool {
    match hook(|h| h.is_dir.clone()) {
        Some(f) => f(path),
        None => std::fs::metadata(resolve(path)).map(|m| m.is_dir()).unwrap_or(false),
    }
}

/// `os.path.exists(path)`
pub fn exists(path: &str) -> bool {
    match hook(|h| h.exists.clone()) {
        Some(f) => f(path),
        None => std::fs::metadata(resolve(path)).is_ok(),
    }
}

/// `os.access(path, os.X_OK)`
pub fn access_x(path: &str) -> bool {
    if let Some(f) = hook(|h| h.access_x.clone()) {
        return f(path);
    }
    let resolved = resolve(path);
    #[cfg(unix)]
    {
        use std::os::unix::ffi::OsStrExt;
        let Ok(c) = std::ffi::CString::new(resolved.as_os_str().as_bytes()) else { return false };
        // SAFETY: `c` is a valid NUL-terminated path for the duration of the call.
        unsafe { libc::access(c.as_ptr(), libc::X_OK) == 0 }
    }
    #[cfg(not(unix))]
    {
        std::fs::metadata(resolved).is_ok()
    }
}

/// `os.listdir(path)` (also `Path(path).iterdir()` names).
pub fn listdir(path: &str) -> io::Result<Vec<String>> {
    if let Some(f) = hook(|h| h.listdir.clone()) {
        return f(path);
    }
    let target = if path.is_empty() { resolve(".") } else { resolve(path) };
    std::fs::read_dir(target)?.map(|entry| entry.map(|e| e.file_name().to_string_lossy().into_owned())).collect()
}

/// `os.path.getmtime(path)`
pub fn getmtime(path: &str) -> io::Result<f64> {
    let modified = std::fs::metadata(resolve(path))?.modified()?;
    let since = modified
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs_f64())
        .unwrap_or_else(|e| -e.duration().as_secs_f64());
    Ok(since)
}

pub fn read_to_string(path: &str) -> io::Result<String> {
    std::fs::read_to_string(resolve(path))
}

pub fn read_bytes(path: &str) -> io::Result<Vec<u8>> {
    std::fs::read(resolve(path))
}

pub fn write_string(path: &str, data: &str) -> io::Result<()> {
    std::fs::write(resolve(path), data)
}

pub fn append_string(path: &str, data: &str) -> io::Result<()> {
    use std::io::Write;
    let mut file = std::fs::OpenOptions::new().append(true).create(true).open(resolve(path))?;
    file.write_all(data.as_bytes())
}

/// `os.remove(path)`
pub fn remove_file(path: &str) -> io::Result<()> {
    std::fs::remove_file(resolve(path))
}

pub fn create_dir_all(path: &str) -> io::Result<()> {
    std::fs::create_dir_all(resolve(path))
}

/// `os.path.expanduser(path)`
pub fn expanduser(path: &str) -> String {
    if cfg!(windows) { expanduser_nt(path) } else { expanduser_posix(path) }
}

fn expanduser_posix(path: &str) -> String {
    if !path.starts_with('~') {
        return path.to_string();
    }
    let i = path[1..].find('/').map_or(path.len(), |i| i + 1);
    let userhome = if i == 1 {
        match environ_get("HOME") {
            Some(home) => home,
            None => match passwd_home(None) {
                Some(home) => home,
                None => return path.to_string(),
            },
        }
    } else {
        match passwd_home(Some(&path[1..i])) {
            Some(home) => home,
            None => return path.to_string(),
        }
    };
    let userhome = userhome.trim_end_matches('/');
    let result = format!("{}{}", userhome, &path[i..]);
    if result.is_empty() { "/".into() } else { result }
}

fn expanduser_nt(path: &str) -> String {
    if !path.starts_with('~') {
        return path.to_string();
    }
    let chars: Vec<char> = path.chars().collect();
    let mut i = 1;
    while i < chars.len() && chars[i] != '\\' && chars[i] != '/' {
        i += 1;
    }
    let mut userhome = if let Some(profile) = environ_get("USERPROFILE") {
        profile
    } else if let Some(homepath) = environ_get("HOMEPATH") {
        pypath::nt::join(&environ_get("HOMEDRIVE").unwrap_or_default(), &[&homepath])
    } else {
        return path.to_string();
    };
    if i != 1 {
        let target: String = chars[1..i].iter().collect();
        if Some(target.clone()) != environ_get("USERNAME") {
            userhome = pypath::nt::join(&pypath::nt::dirname(&userhome), &[&target]);
        }
    }
    format!("{}{}", userhome, chars[i..].iter().collect::<String>())
}

#[cfg(unix)]
fn passwd_home(user: Option<&str>) -> Option<String> {
    use std::ffi::{CStr, CString};
    let mut buf = vec![0 as libc::c_char; 16384];
    let mut pwd: libc::passwd = unsafe { std::mem::zeroed() };
    let mut result: *mut libc::passwd = std::ptr::null_mut();
    // SAFETY: buffers are valid and sized; libc fills `pwd` and sets `result`.
    let rc = unsafe {
        match user {
            None => libc::getpwuid_r(libc::getuid(), &mut pwd, buf.as_mut_ptr(), buf.len(), &mut result),
            Some(name) => {
                let cname = CString::new(name).ok()?;
                libc::getpwnam_r(cname.as_ptr(), &mut pwd, buf.as_mut_ptr(), buf.len(), &mut result)
            }
        }
    };
    if rc != 0 || result.is_null() {
        return None;
    }
    // SAFETY: on success `pw_dir` points into `buf`.
    Some(unsafe { CStr::from_ptr(pwd.pw_dir) }.to_string_lossy().into_owned())
}

#[cfg(not(unix))]
fn passwd_home(_user: Option<&str>) -> Option<String> {
    None
}

/// `getpass.getuser()`
pub fn getuser() -> String {
    for key in ["LOGNAME", "USER", "LNAME", "USERNAME"] {
        if let Some(user) = environ_get(key).filter(|u| !u.is_empty()) {
            return user;
        }
    }
    #[cfg(unix)]
    {
        use std::ffi::CStr;
        let mut buf = vec![0 as libc::c_char; 16384];
        let mut pwd: libc::passwd = unsafe { std::mem::zeroed() };
        let mut result: *mut libc::passwd = std::ptr::null_mut();
        // SAFETY: valid buffers for getpwuid_r.
        let rc = unsafe { libc::getpwuid_r(libc::getuid(), &mut pwd, buf.as_mut_ptr(), buf.len(), &mut result) };
        if rc == 0 && !result.is_null() {
            // SAFETY: on success `pw_name` points into `buf`.
            return unsafe { CStr::from_ptr(pwd.pw_name) }.to_string_lossy().into_owned();
        }
    }
    panic!("OSError: No username set in the environment")
}

/// `tempfile.gettempdir()`
pub fn gettempdir() -> String {
    for key in ["TMPDIR", "TEMP", "TMP"] {
        if let Some(dir) = environ_get(key).filter(|d| !d.is_empty())
            && is_dir(&dir)
        {
            return pypath::abspath(&dir);
        }
    }
    let fallbacks: Vec<String> = if cfg!(windows) {
        vec![
            expanduser("~\\AppData\\Local\\Temp"),
            "c:\\temp".into(),
            "c:\\tmp".into(),
            "\\temp".into(),
            "\\tmp".into(),
        ]
    } else {
        vec!["/tmp".into(), "/var/tmp".into(), "/usr/tmp".into()]
    };
    fallbacks.into_iter().find(|d| is_dir(d)).unwrap_or_else(getcwd)
}

// ---------------------------------------------------------------------------
// which
// ---------------------------------------------------------------------------

fn access_check(path: &str) -> bool {
    exists(path) && access_x(path) && !is_dir(path)
}

/// `shutil.which(cmd)` (Python 3.11 semantics, without memoization).
pub fn which(cmd: &str) -> Option<String> {
    if let Some(f) = hook(|h| h.which.clone()) {
        return f(cmd);
    }
    shutil_which(cmd)
}

pub fn shutil_which(cmd: &str) -> Option<String> {
    if !pypath::dirname(cmd).is_empty() {
        return if access_check(cmd) { Some(cmd.to_string()) } else { None };
    }
    let path = match environ_get("PATH") {
        Some(p) => p,
        None => {
            if cfg!(windows) {
                ".;C:\\bin".into()
            } else {
                "/bin:/usr/bin".into()
            }
        }
    };
    if path.is_empty() {
        return None;
    }
    let mut dirs: Vec<String> = path.split(pypath::PATHSEP).map(str::to_string).collect();
    let files: Vec<String> = if cfg!(windows) {
        if !dirs.iter().any(|d| d == ".") {
            dirs.insert(0, ".".into());
        }
        let pathext = environ_get("PATHEXT")
            .filter(|p| !p.is_empty())
            .unwrap_or_else(|| ".COM;.EXE;.BAT;.CMD;.VBS;.JS;.WS;.MSC".into());
        let exts: Vec<&str> = pathext.split(pypath::PATHSEP).filter(|e| !e.is_empty()).collect();
        if exts.iter().any(|e| cmd.to_lowercase().ends_with(&e.to_lowercase())) {
            vec![cmd.to_string()]
        } else {
            exts.iter().map(|e| format!("{cmd}{e}")).collect()
        }
    } else {
        vec![cmd.to_string()]
    };
    let mut seen: Vec<String> = Vec::new();
    for dir in dirs {
        let norm = if cfg!(windows) { dir.to_lowercase().replace('/', "\\") } else { dir.clone() };
        if seen.contains(&norm) {
            continue;
        }
        seen.push(norm);
        for file in &files {
            let name = pypath::join(&dir, &[file]);
            if access_check(&name) {
                return Some(name);
            }
        }
    }
    None
}

// ---------------------------------------------------------------------------
// subprocesses
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Stdio {
    Inherit,
    Pipe,
    Null,
    /// `stderr=STDOUT`
    ToStdout,
}

/// Arguments of a `subprocess.Popen` call that is run to completion.
#[derive(Debug, Clone, PartialEq)]
pub struct ProcSpec {
    pub args: Vec<String>,
    /// `shell=True`: `args[0]` is a command line for `/bin/sh -c` (or `cmd /c`).
    pub shell: bool,
    pub stdin: Stdio,
    pub stdout: Stdio,
    pub stderr: Stdio,
    pub env: Option<Vec<(String, String)>>,
}

impl ProcSpec {
    /// `Popen(args, stdout=PIPE)`
    pub fn new<S: AsRef<str>>(args: &[S]) -> Self {
        ProcSpec {
            args: args.iter().map(|a| a.as_ref().to_string()).collect(),
            shell: false,
            stdin: Stdio::Inherit,
            stdout: Stdio::Pipe,
            stderr: Stdio::Inherit,
            env: None,
        }
    }

    /// `Popen(command, shell=True, stdout=PIPE)`
    pub fn shell(command: &str) -> Self {
        ProcSpec { shell: true, ..ProcSpec::new(&[command]) }
    }

    pub fn stdin(mut self, mode: Stdio) -> Self {
        self.stdin = mode;
        self
    }

    pub fn stdout(mut self, mode: Stdio) -> Self {
        self.stdout = mode;
        self
    }

    pub fn stderr(mut self, mode: Stdio) -> Self {
        self.stderr = mode;
        self
    }

    pub fn env(mut self, env: Vec<(String, String)>) -> Self {
        self.env = Some(env);
        self
    }

    /// The command line as a single string (useful for test hooks).
    pub fn command_line(&self) -> String {
        self.args.join(" ")
    }
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ProcOutput {
    pub stdout: Vec<u8>,
    pub stderr: Vec<u8>,
    pub returncode: i32,
}

impl ProcOutput {
    pub fn with_stdout(stdout: impl AsRef<[u8]>) -> Self {
        ProcOutput { stdout: stdout.as_ref().to_vec(), ..Default::default() }
    }

    pub fn with_stderr(stderr: impl AsRef<[u8]>) -> Self {
        ProcOutput { stderr: stderr.as_ref().to_vec(), ..Default::default() }
    }

    /// `proc.stdout.read().decode('utf-8')`
    pub fn stdout_str(&self) -> String {
        pystr::decode_utf8(&self.stdout)
    }

    pub fn stderr_str(&self) -> String {
        pystr::decode_utf8(&self.stderr)
    }

    /// `[line.decode('utf-8') for line in proc.stdout.readlines()]`, keeping line endings.
    pub fn stdout_lines(&self) -> Vec<String> {
        bytes_lines(&self.stdout)
    }

    pub fn stderr_lines(&self) -> Vec<String> {
        bytes_lines(&self.stderr)
    }
}

/// Binary-mode `readlines()` (splits after each `\n`), each line decoded with
/// [`pystr::decode_utf8`].
pub fn bytes_lines(data: &[u8]) -> Vec<String> {
    data.split_inclusive(|&b| b == b'\n').map(pystr::decode_utf8).collect()
}

/// Runs `spec` to completion and collects piped output.
pub fn run(spec: &ProcSpec) -> io::Result<ProcOutput> {
    if let Some(f) = hook(|h| h.run.clone()) {
        return f(spec);
    }
    run_real(spec)
}

fn base_command(args: &[String], shell: bool) -> StdCommand {
    if shell {
        #[cfg(windows)]
        {
            use std::os::windows::process::CommandExt;
            let comspec = environ_get("COMSPEC").unwrap_or_else(|| "cmd.exe".into());
            let mut cmd = StdCommand::new(comspec);
            cmd.raw_arg(format!("/c \"{}\"", args.join(" ")));
            cmd
        }
        #[cfg(not(windows))]
        {
            let mut cmd = StdCommand::new("/bin/sh");
            cmd.arg("-c").args(args);
            cmd
        }
    } else {
        let mut cmd = StdCommand::new(&args[0]);
        cmd.args(&args[1..]);
        cmd
    }
}

fn configure(cmd: &mut StdCommand, env: &Option<Vec<(String, String)>>) {
    if let Some(env) = env {
        cmd.env_clear();
        cmd.envs(env.iter().map(|(k, v)| (k, v)));
    } else if let Some(env) = hook(|h| h.env.clone()) {
        cmd.env_clear();
        cmd.envs(env);
    }
    if let Some(cwd) = hook(|h| h.cwd.clone()) {
        cmd.current_dir(cwd);
    }
}

fn to_std(mode: Stdio) -> StdStdio {
    match mode {
        Stdio::Inherit => StdStdio::inherit(),
        Stdio::Pipe | Stdio::ToStdout => StdStdio::piped(),
        Stdio::Null => StdStdio::null(),
    }
}

fn run_real(spec: &ProcSpec) -> io::Result<ProcOutput> {
    let mut cmd = base_command(&spec.args, spec.shell);
    configure(&mut cmd, &spec.env);
    cmd.stdin(to_std(spec.stdin));
    let merged = spec.stderr == Stdio::ToStdout && spec.stdout == Stdio::Pipe;
    let mut merged_reader = None;
    if merged {
        let (reader, writer) = io::pipe()?;
        cmd.stdout(writer.try_clone()?);
        cmd.stderr(writer);
        merged_reader = Some(reader);
    } else {
        cmd.stdout(to_std(spec.stdout));
        cmd.stderr(to_std(spec.stderr));
    }
    let mut child = cmd.spawn().map_err(|e| python_like_error(e, &spec.args[0]))?;
    drop(cmd);
    let stdout_thread = match merged_reader {
        Some(mut reader) => Some(std::thread::spawn(move || {
            let mut buf = Vec::new();
            let _ = reader.read_to_end(&mut buf);
            buf
        })),
        None => child.stdout.take().map(|mut out| {
            std::thread::spawn(move || {
                let mut buf = Vec::new();
                let _ = out.read_to_end(&mut buf);
                buf
            })
        }),
    };
    let stderr_thread = child.stderr.take().map(|mut err| {
        std::thread::spawn(move || {
            let mut buf = Vec::new();
            let _ = err.read_to_end(&mut buf);
            buf
        })
    });
    let stdout = stdout_thread.map(|t| t.join().unwrap_or_default()).unwrap_or_default();
    let stderr = stderr_thread.map(|t| t.join().unwrap_or_default()).unwrap_or_default();
    let status = child.wait()?;
    Ok(ProcOutput { stdout, stderr, returncode: status.code().unwrap_or(-1) })
}

/// The OS description of `err` without Rust's " (os error N)" suffix.
fn os_description(err: &io::Error, code: i32) -> String {
    let text = err.to_string();
    let description = text.strip_suffix(&format!(" (os error {code})")).unwrap_or(&text);
    // CPython strips trailing dots and whitespace from FormatMessage text.
    if cfg!(windows) {
        description.trim_end_matches(|c: char| c == '.' || c.is_whitespace()).to_string()
    } else {
        description.to_string()
    }
}

/// Formats spawn errors like the text of Python's `OSError`: on Windows
/// `CreateProcess` failures carry no file name.
pub fn python_like_error(err: io::Error, program: &str) -> io::Error {
    // std searches PATH itself on Windows and reports a miss without an OS
    // code; CPython's CreateProcess fails with ERROR_FILE_NOT_FOUND instead.
    let err = if cfg!(windows) && err.raw_os_error().is_none() && err.kind() == io::ErrorKind::NotFound {
        io::Error::from_raw_os_error(2)
    } else {
        err
    };
    let Some(code) = err.raw_os_error() else { return err };
    let description = os_description(&err, code);
    let msg = if cfg!(windows) {
        format!("[WinError {code}] {description}")
    } else {
        format!("[Errno {code}] {description}: {}", crate::pyvalue::str_repr(program))
    };
    io::Error::new(err.kind(), msg)
}

/// Raises an error of `open(filename)` like Python: on Windows the C runtime
/// reports an errno instead of the Windows error code.
pub fn raise_for(err: io::Error, filename: &str) -> ! {
    let Some(code) = err.raw_os_error() else { raise(err) };
    let (errno, description) = if cfg!(windows) {
        match code {
            2 | 3 => (2, "No such file or directory".to_string()),
            5 => (13, "Permission denied".to_string()),
            80 | 183 => (17, "File exists".to_string()),
            _ => raise_listdir(err, filename),
        }
    } else {
        (code, os_description(&err, code))
    };
    let msg = format!("[Errno {errno}] {description}: {}", crate::pyvalue::str_repr(filename));
    raise(io::Error::new(err.kind(), msg))
}

/// Raises an error of `os.listdir(path)` like Python (`[WinError N]` on Windows).
pub fn raise_listdir(err: io::Error, path: &str) -> ! {
    let Some(code) = err.raw_os_error() else { raise(err) };
    let description = os_description(&err, code);
    let prefix = if cfg!(windows) { "WinError" } else { "Errno" };
    let msg = format!("[{prefix} {code}] {description}: {}", crate::pyvalue::str_repr(path));
    raise(io::Error::new(err.kind(), msg))
}

/// Raises `err` as the `OSError` subclass Python picks for its errno.
pub fn raise(err: io::Error) -> ! {
    let class = match err.kind() {
        io::ErrorKind::NotFound => "FileNotFoundError",
        io::ErrorKind::PermissionDenied => "PermissionError",
        io::ErrorKind::AlreadyExists => "FileExistsError",
        io::ErrorKind::NotADirectory => "NotADirectoryError",
        io::ErrorKind::IsADirectory => "IsADirectoryError",
        _ => "OSError",
    };
    panic!("{class}: {err}")
}

/// `subprocess.check_output(args, ...)`: `Err((returncode, output))` on a non-zero exit.
pub fn check_output(spec: &ProcSpec) -> io::Result<Result<String, (i32, String)>> {
    let out = run(spec)?;
    let text = out.stdout_str();
    if out.returncode != 0 { Ok(Err((out.returncode, text))) } else { Ok(Ok(text)) }
}

/// Runs `command` through the shell with stdin held open and stdout+stderr
/// merged, waiting up to `timeout` seconds; `Ok(None)` when it timed out (it and
/// its descendants are killed). Like the original, the output pipe is read only
/// after the process exited, so a command that fills the pipe buffer times out.
pub fn run_shell_with_timeout(command: &str, env: &[(String, String)], timeout: f64) -> io::Result<Option<Vec<u8>>> {
    if let Some(f) = hook(|h| h.run_timeout.clone()) {
        return f(command, env, timeout);
    }
    let mut cmd = base_command(&[command.to_string()], true);
    configure(&mut cmd, &Some(env.to_vec()));
    let (mut reader, writer) = io::pipe()?;
    cmd.stdin(StdStdio::piped()).stdout(writer.try_clone()?).stderr(writer);
    let mut child = cmd.spawn()?;
    drop(cmd);
    let stdin_keepalive = child.stdin.take();
    let deadline = Instant::now() + Duration::from_secs_f64(timeout.max(0.0));
    let mut delay = Duration::from_micros(500);
    loop {
        if child.try_wait()?.is_some() {
            break;
        }
        let now = Instant::now();
        if now >= deadline {
            for pid in descendants(child.id()) {
                if !kill_pid(pid) {
                    crate::logs::debug(&format!(
                        "Rerun: process PID {} ({}) could not be terminated",
                        pid,
                        process_exe(pid).unwrap_or_default()
                    ));
                }
            }
            if child.kill().is_err() {
                crate::logs::debug(&format!(
                    "Rerun: process PID {} ({}) could not be terminated",
                    child.id(),
                    process_exe(child.id()).unwrap_or_default()
                ));
            }
            let _ = child.wait();
            drop(stdin_keepalive);
            return Ok(None);
        }
        std::thread::sleep(delay.min(deadline - now));
        delay = (delay * 2).min(Duration::from_millis(50));
    }
    let mut output = Vec::new();
    reader.read_to_end(&mut output)?;
    drop(stdin_keepalive);
    Ok(Some(output))
}

// ---------------------------------------------------------------------------
// processes (psutil replacements)
// ---------------------------------------------------------------------------

fn process_table() -> Option<sysinfo::System> {
    let mut sys = sysinfo::System::new().ok()?;
    sys.refresh_processes_specifics(
        sysinfo::ProcessesToUpdate::All,
        true,
        sysinfo::ProcessRefreshKind::nothing().with_exe(sysinfo::UpdateKind::OnlyIfNotSet),
    );
    Some(sys)
}

/// Chain of `(pid, name)` from `pid` up to the root (`psutil.Process.parent()` walk).
pub fn process_ancestry(pid: u32) -> Vec<(u32, String)> {
    let Some(sys) = process_table() else { return Vec::new() };
    let mut chain = Vec::new();
    let mut current = Some(sysinfo::Pid::from_u32(pid));
    while let Some(p) = current {
        if p.as_u32() == 0 || chain.iter().any(|(seen, _)| *seen == p.as_u32()) {
            break;
        }
        let Some(proc_) = sys.process(p) else { break };
        chain.push((p.as_u32(), proc_.name().to_string_lossy().into_owned()));
        current = proc_.parent();
    }
    chain
}

/// Parent pid of the current process (`psutil.Process(os.getpid()).parent().pid`).
pub fn parent_pid() -> Option<u32> {
    #[cfg(unix)]
    {
        Some(std::os::unix::process::parent_id())
    }
    #[cfg(not(unix))]
    {
        let sys = process_table()?;
        sys.process(sysinfo::Pid::from_u32(std::process::id())).and_then(|p| p.parent()).map(|p| p.as_u32())
    }
}

fn descendants(pid: u32) -> Vec<u32> {
    let Some(sys) = process_table() else { return Vec::new() };
    let mut result = Vec::new();
    let mut frontier = vec![pid];
    while let Some(parent) = frontier.pop() {
        for (child_pid, proc_) in sys.processes() {
            if proc_.parent().map(|p| p.as_u32()) == Some(parent) && !result.contains(&child_pid.as_u32()) {
                result.push(child_pid.as_u32());
                frontier.push(child_pid.as_u32());
            }
        }
    }
    result
}

fn kill_pid(pid: u32) -> bool {
    let Some(sys) = process_table() else { return false };
    sys.process(sysinfo::Pid::from_u32(pid)).is_none_or(|p| p.kill())
}

fn process_exe(pid: u32) -> Option<String> {
    let sys = process_table()?;
    sys.process(sysinfo::Pid::from_u32(pid)).and_then(|p| p.exe()).map(|p| p.to_string_lossy().into_owned())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tests_start_with_path_only_environment() {
        assert!(environ_get("PATH").is_some());
        assert_eq!(environ().len(), 1);
        assert!(environ_get("HOME").is_none());
    }

    #[test]
    #[cfg(unix)]
    fn spawn_errors_are_raised_like_python() {
        let err = run(&ProcSpec::new(&["/nonexistent/prog"])).unwrap_err();
        assert_eq!(err.to_string(), "[Errno 2] No such file or directory: '/nonexistent/prog'");
        let raised = crate::exc::catch(|| raise(err)).unwrap_err();
        assert_eq!(raised.message, "FileNotFoundError: [Errno 2] No such file or directory: '/nonexistent/prog'");

        let err = run(&ProcSpec::new(&["/"])).unwrap_err();
        assert_eq!(err.to_string(), "[Errno 13] Permission denied: '/'");
        let raised = crate::exc::catch(|| raise(err)).unwrap_err();
        assert_eq!(raised.message, "PermissionError: [Errno 13] Permission denied: '/'");
    }

    #[test]
    #[cfg(windows)]
    fn spawn_errors_are_raised_like_python() {
        let err = run(&ProcSpec::new(&["thefuck-rs-no-such-program"])).unwrap_err();
        let expected = format!("[WinError 2] {}", os_description(&io::Error::from_raw_os_error(2), 2));
        assert_eq!(err.to_string(), expected);
        let raised = crate::exc::catch(|| raise(err)).unwrap_err();
        assert_eq!(raised.message, format!("FileNotFoundError: {expected}"));

        let missing = std::fs::File::open("thefuck-rs-missing.tar").unwrap_err();
        let raised = crate::exc::catch(|| raise_for(missing, "thefuck-rs-missing.tar")).unwrap_err();
        assert_eq!(raised.message, "FileNotFoundError: [Errno 2] No such file or directory: 'thefuck-rs-missing.tar'");
    }

    #[test]
    #[cfg(unix)]
    fn expanduser_uses_home() {
        with_hooks(|h| h.env = Some(vec![("HOME".into(), "/home/u/".into())]));
        assert_eq!(expanduser("~/.bashrc"), "/home/u/.bashrc");
        assert_eq!(expanduser("~"), "/home/u");
        assert_eq!(expanduser("x/~"), "x/~");
    }

    #[test]
    fn run_hook_is_used() {
        with_hooks(|h| h.run = Some(Rc::new(|spec: &ProcSpec| Ok(ProcOutput::with_stdout(spec.command_line())))));
        assert_eq!(run(&ProcSpec::new(&["a", "b"])).unwrap().stdout_str(), "a b");
    }

    #[test]
    #[cfg(unix)]
    fn runs_real_processes() {
        let out = run(&ProcSpec::shell("echo out; echo err >&2").stderr(Stdio::ToStdout)).unwrap();
        assert_eq!(out.stdout_str(), "out\nerr\n");
        let out = run_shell_with_timeout("echo hi", &[("PATH".into(), "/bin:/usr/bin".into())], 3.0).unwrap();
        assert_eq!(out, Some(b"hi\n".to_vec()));
        let out = run_shell_with_timeout("sleep 5", &[("PATH".into(), "/bin:/usr/bin".into())], 0.2).unwrap();
        assert_eq!(out, None);
    }
}
