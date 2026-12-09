use crate::os;
use crate::pystr;
use crate::utils::{memoize, which};

/// `thefuck.specific.brew.brew_available`
pub fn brew_available() -> bool {
    which("brew").is_some()
}

/// `get_brew_path_prefix()`: `brew --prefix`, or `None` on any failure.
pub fn get_brew_path_prefix() -> Option<String> {
    memoize("specific.brew.get_brew_path_prefix", "", || {
        match os::check_output(&os::ProcSpec::new(&["brew", "--prefix"])) {
            Ok(Ok(out)) => Some(pystr::strip(&out).to_string()),
            _ => None,
        }
    })
}
