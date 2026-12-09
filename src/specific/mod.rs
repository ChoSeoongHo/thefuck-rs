//! Helpers shared by groups of rules (`thefuck/specific`).

pub mod archlinux;
pub mod brew;
pub mod git;
pub mod npm;
pub mod sudo;

use crate::utils::which;

/// `thefuck.specific.apt.apt_available`
pub fn apt_available() -> bool {
    which("apt-get").is_some()
}

/// `thefuck.specific.dnf.dnf_available`
pub fn dnf_available() -> bool {
    which("dnf").is_some()
}

/// `thefuck.specific.nix.nix_available`
pub fn nix_available() -> bool {
    which("nix").is_some()
}

/// `thefuck.specific.yum.yum_available`
pub fn yum_available() -> bool {
    which("yum").is_some()
}
