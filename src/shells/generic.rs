use super::Shell;

pub struct Generic;

impl Shell for Generic {
    fn key(&self) -> &'static str {
        "generic"
    }

    fn friendly_name(&self) -> &'static str {
        "Generic Shell"
    }
}
