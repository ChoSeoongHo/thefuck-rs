//! Python exceptions are modelled as panics: code that would raise in the
//! original panics here, and the places where the original catches broad
//! exceptions (`Rule.is_match`, settings loading, the top level) use [`catch`].

use std::cell::{Cell, RefCell};
use std::panic::{self, AssertUnwindSafe};
use std::sync::Once;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Exception {
    pub message: String,
    pub location: String,
}

impl Exception {
    pub fn new(message: impl Into<String>) -> Self {
        Exception { message: message.into(), location: String::new() }
    }

    /// Text in the shape of `traceback.format_exception`.
    pub fn trace(&self) -> String {
        if self.location.is_empty() {
            format!("Traceback (most recent call last):\n{}\n", self.message)
        } else {
            format!("Traceback (most recent call last):\n  File \"{}\"\n{}\n", self.location, self.message)
        }
    }
}

thread_local! {
    static SUPPRESS: Cell<usize> = const { Cell::new(0) };
    static LAST: RefCell<Option<Exception>> = const { RefCell::new(None) };
}

static HOOK: Once = Once::new();

fn payload_message(payload: &(dyn std::any::Any + Send)) -> String {
    if let Some(s) = payload.downcast_ref::<&str>() {
        (*s).to_string()
    } else if let Some(s) = payload.downcast_ref::<String>() {
        s.clone()
    } else {
        "unknown error".to_string()
    }
}

/// Installs the panic hook that silences panics raised inside [`catch`].
pub fn install_hook() {
    HOOK.call_once(|| {
        let default = panic::take_hook();
        panic::set_hook(Box::new(move |info| {
            if SUPPRESS.with(Cell::get) > 0 {
                let location = info.location().map(|l| format!("{}:{}", l.file(), l.line())).unwrap_or_default();
                LAST.with(|l| *l.borrow_mut() = Some(Exception { message: payload_message(info.payload()), location }));
            } else {
                default(info);
            }
        }));
    });
}

/// Runs `f`, converting a panic into an [`Exception`] (Python's `try/except Exception`).
pub fn catch<R>(f: impl FnOnce() -> R) -> Result<R, Exception> {
    install_hook();
    SUPPRESS.with(|s| s.set(s.get() + 1));
    let result = panic::catch_unwind(AssertUnwindSafe(f));
    SUPPRESS.with(|s| s.set(s.get() - 1));
    result.map_err(|payload| {
        LAST.with(|l| l.borrow_mut().take()).unwrap_or_else(|| Exception::new(payload_message(payload.as_ref())))
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn catches_panics_with_message() {
        let err = catch(|| -> i32 { panic!("OSError: Denied") }).unwrap_err();
        assert_eq!(err.message, "OSError: Denied");
        assert!(err.trace().starts_with("Traceback (most recent call last):\n"));
        assert_eq!(catch(|| 5).unwrap(), 5);
    }
}
