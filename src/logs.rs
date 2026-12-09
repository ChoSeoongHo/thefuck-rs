//! Port of `thefuck/logs.py`.

use std::time::Instant;

use crate::conf::settings;
use crate::exc::Exception;
use crate::output;
use crate::shells::ShellConfiguration;
use crate::types::CorrectedCommand;

pub const FORE_RED: &str = "\u{1b}[31m";
pub const FORE_GREEN: &str = "\u{1b}[32m";
pub const FORE_BLUE: &str = "\u{1b}[34m";
pub const FORE_WHITE: &str = "\u{1b}[37m";
pub const BACK_RED: &str = "\u{1b}[41m";
pub const STYLE_BRIGHT: &str = "\u{1b}[1m";
pub const STYLE_RESET_ALL: &str = "\u{1b}[0m";

/// Returns `color_` unless colors are disabled.
pub fn color(color_: &str) -> String {
    if settings().borrow().no_colors() { String::new() } else { color_.to_string() }
}

fn warn_color() -> String {
    color(&format!("{BACK_RED}{FORE_WHITE}{STYLE_BRIGHT}"))
}

pub fn warn(title: &str) {
    output::stderr(&format!("{}[WARN] {}{}\n", warn_color(), title, color(STYLE_RESET_ALL)));
}

pub fn exception(title: &str, exc: &Exception) {
    let warn = warn_color();
    let reset = color(STYLE_RESET_ALL);
    output::stderr(&format!(
        "{warn}[WARN] {title}:{reset}\n{}{warn}----------------------------{reset}\n\n",
        exc.trace()
    ));
}

pub fn rule_failed(rule_name: &str, exc: &Exception) {
    exception(&format!("Rule {rule_name}"), exc);
}

pub fn failed(msg: &str) {
    output::stderr(&format!("{}{}{}\n", color(FORE_RED), msg, color(STYLE_RESET_ALL)));
}

pub fn show_corrected_command(corrected_command: &CorrectedCommand) {
    output::stderr(&format!(
        "{}{}{}{}{}\n",
        crate::consts::USER_COMMAND_MARK,
        color(STYLE_BRIGHT),
        corrected_command.script,
        color(STYLE_RESET_ALL),
        if corrected_command.side_effect.is_some() { " (+side effect)" } else { "" }
    ));
}

pub fn confirm_text(corrected_command: &CorrectedCommand) {
    let reset = color(STYLE_RESET_ALL);
    let blue = color(FORE_BLUE);
    output::stderr(&format!(
        "{}\u{1b}[1K\r{}{}{}{} [{}enter{}/{}↑{}/{}↓{}/{}ctrl+c{}]",
        crate::consts::USER_COMMAND_MARK,
        color(STYLE_BRIGHT),
        corrected_command.script,
        reset,
        if corrected_command.side_effect.is_some() { " (+side effect)" } else { "" },
        color(FORE_GREEN),
        reset,
        blue,
        reset,
        blue,
        reset,
        color(FORE_RED),
        reset,
    ));
}

pub fn debug(msg: &str) {
    if settings().borrow().debug() {
        output::stderr(&format!(
            "{}{}DEBUG:{} {}\n",
            color(FORE_BLUE),
            color(STYLE_BRIGHT),
            color(STYLE_RESET_ALL),
            msg
        ));
    }
}

/// `str(datetime.timedelta)`
pub fn format_timedelta(elapsed: std::time::Duration) -> String {
    let total_us = elapsed.as_micros();
    let us = total_us % 1_000_000;
    let total_s = total_us / 1_000_000;
    let days = total_s / 86_400;
    let rem = total_s % 86_400;
    let (h, m, s) = (rem / 3600, rem % 3600 / 60, rem % 60);
    let mut out = String::new();
    if days > 0 {
        out.push_str(&format!("{} day{}, ", days, if days == 1 { "" } else { "s" }));
    }
    out.push_str(&format!("{h}:{m:02}:{s:02}"));
    if us > 0 {
        out.push_str(&format!(".{us:06}"));
    }
    out
}

/// `logs.debug_time(msg)`: logs the elapsed time when dropped.
pub struct DebugTime {
    msg: String,
    started: Instant,
}

impl Drop for DebugTime {
    fn drop(&mut self) {
        debug(&format!("{} took: {}", self.msg, format_timedelta(self.started.elapsed())));
    }
}

pub fn debug_time(msg: impl Into<String>) -> DebugTime {
    DebugTime { msg: msg.into(), started: Instant::now() }
}

pub fn how_to_configure_alias(configuration_details: Option<&ShellConfiguration>) {
    let bold = color(STYLE_BRIGHT);
    let reset = color(STYLE_RESET_ALL);
    output::println(&format!("Seems like {bold}fuck{reset} alias isn't configured!"));
    if let Some(details) = configuration_details {
        output::println(&format!(
            "Please put {bold}{}{reset} in your {bold}{}{reset} and apply changes with {bold}{}{reset} or restart your shell.",
            details.content, details.path, details.reload
        ));
        if details.can_configure_automatically {
            output::println(&format!("Or run {bold}fuck{reset} a second time to configure it automatically."));
        }
    }
    output::println("More details - https://github.com/nvbn/thefuck#manual-installation");
}

pub fn already_configured(configuration_details: &ShellConfiguration) {
    let bold = color(STYLE_BRIGHT);
    let reset = color(STYLE_RESET_ALL);
    output::println(&format!(
        "Seems like {bold}fuck{reset} alias already configured!\nFor applying changes run {bold}{}{reset} or restart your shell.",
        configuration_details.reload
    ));
}

pub fn configured_successfully(configuration_details: &ShellConfiguration) {
    let bold = color(STYLE_BRIGHT);
    let reset = color(STYLE_RESET_ALL);
    output::println(&format!(
        "{bold}fuck{reset} alias configured successfully!\nFor applying changes run {bold}{}{reset} or restart your shell.",
        configuration_details.reload
    ));
}

pub fn version(thefuck_version: &str, runtime_version: &str, shell_info: &str) {
    output::stderr(&format!("The Fuck {thefuck_version} using {runtime_version} and {shell_info}\n"));
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::*;

    #[test]
    fn test_color() {
        settings().borrow_mut().set("no_colors", false);
        assert_eq!(color("red"), "red");
        settings().borrow_mut().set("no_colors", true);
        assert_eq!(color("red"), "");
    }

    #[test]
    fn test_debug() {
        no_colors();
        for (debug_enabled, expected) in [(true, "DEBUG: test\n"), (false, "")] {
            settings().borrow_mut().set("debug", debug_enabled);
            capture();
            debug("test");
            assert_eq!(capture(), (String::new(), expected.to_string()));
        }
    }

    #[test]
    fn timedelta_format() {
        use std::time::Duration;
        assert_eq!(format_timedelta(Duration::from_micros(1_234)), "0:00:00.001234");
        assert_eq!(format_timedelta(Duration::from_secs(3_661)), "1:01:01");
        assert_eq!(format_timedelta(Duration::from_secs(90_000)), "1 day, 1:00:00");
    }
}
