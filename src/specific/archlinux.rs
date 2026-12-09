use crate::os;
use crate::pystr;
use crate::utils::{memoize, which};

/// `get_pkgfile(command)`: packages that provide `command` according to `pkgfile`.
pub fn get_pkgfile(command: &str) -> Vec<String> {
    memoize("specific.archlinux.get_pkgfile", command, || {
        let mut command = pystr::strip(command);
        if let Some(rest) = command.strip_prefix("sudo ") {
            command = rest;
        }
        let command = command.split(' ').next().unwrap_or("");
        let spec = os::ProcSpec::new(&["pkgfile", "-b", "-v", command]).stderr(os::Stdio::Null);
        match os::check_output(&spec).unwrap_or_else(|e| os::raise(e)) {
            Ok(out) => {
                let out = out.replace("\r\n", "\n").replace('\r', "\n");
                pystr::splitlines(&out)
                    .iter()
                    .map(|package| {
                        pystr::split_ws(package)
                            .first()
                            .unwrap_or_else(|| panic!("IndexError: list index out of range"))
                            .to_string()
                    })
                    .collect()
            }
            Err((1, output)) if output.is_empty() => Vec::new(),
            Err((code, _)) => panic!(
                "CalledProcessError: Command '['pkgfile', '-b', '-v', '{command}']' returned non-zero exit status {code}."
            ),
        }
    })
}

/// `archlinux_env()`: `(enabled_by_default, pacman)`.
pub fn archlinux_env() -> (bool, Option<&'static str>) {
    let pacman = if which("yay").is_some() {
        "yay"
    } else if which("pikaur").is_some() {
        "pikaur"
    } else if which("yaourt").is_some() {
        "yaourt"
    } else if which("pacman").is_some() {
        "sudo pacman"
    } else {
        return (false, None);
    };
    (which("pkgfile").is_some(), Some(pacman))
}
