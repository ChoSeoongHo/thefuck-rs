use crate::argument_parser::Parser;
use crate::consts::VERSION;
use crate::logs;
use crate::os;
use crate::shells::shell;

use super::alias::print_alias;
use super::fix_command::fix_command;

pub const RUNTIME_VERSION: &str = concat!("Rust ", env!("THEFUCK_RUSTC_VERSION"));

/// `thefuck` entry point; returns the exit status.
pub fn main(argv: &[String]) -> i32 {
    crate::system::init_output();
    let parser = Parser::new();
    let known_args = match parser.parse(argv) {
        Ok(args) => args,
        Err(error) => {
            parser.print_error(&error);
            return 2;
        }
    };

    if known_args.help {
        parser.print_help();
    } else if known_args.version {
        logs::version(VERSION, RUNTIME_VERSION, &shell().info());
    } else if known_args.alias.as_deref().is_some_and(|a| !a.is_empty()) {
        // The alias is checked before `TF_HISTORY`, otherwise it might mess with subshells (#921).
        print_alias(&known_args);
    } else if !known_args.command.is_empty() || os::environ_contains("TF_HISTORY") {
        return fix_command(&known_args);
    } else if let Some(log) = known_args.shell_logger.as_ref().filter(|l| !l.is_empty()) {
        #[cfg(unix)]
        return super::shell_logger::shell_logger(log);
        #[cfg(not(unix))]
        {
            let _ = log;
            logs::warn("Shell logger supports only Linux and macOS");
        }
    } else {
        parser.print_usage();
    }
    0
}
