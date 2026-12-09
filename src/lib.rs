//! Rust port of The Fuck: corrects errors in previous console commands.

pub mod argument_parser;
pub mod conf;
pub mod consts;
pub mod corrector;
pub mod difflib;
pub mod entrypoints;
pub mod exc;
pub mod logs;
pub mod os;
pub mod output;
pub mod output_readers;
pub mod pprint;
pub mod prelude;
pub mod pypath;
pub mod pyre;
pub mod pystr;
pub mod pyvalue;
pub mod rules;
pub mod screen;
pub mod shells;
pub mod shlex;
pub mod specific;
pub mod system;
#[cfg(test)]
pub mod testing;
pub mod types;
pub mod ui;
pub mod utils;
