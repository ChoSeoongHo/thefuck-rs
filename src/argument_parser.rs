//! Port of `thefuck/argument_parser.py`, including the parts of Python 3.11's
//! `argparse` it relies on (option matching, error messages, help layout).

use crate::consts::ARGUMENT_PLACEHOLDER;
use crate::output;
use crate::pyre;
use crate::pyvalue::str_repr;
use crate::utils::get_alias;

/// Parsed command line (`argparse.Namespace`).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Arguments {
    pub version: bool,
    pub alias: Option<String>,
    pub shell_logger: Option<String>,
    pub enable_experimental_instant_mode: bool,
    pub help: bool,
    pub yes: bool,
    pub repeat: bool,
    pub debug: bool,
    pub force_command: Option<String>,
    pub command: Vec<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Nargs {
    Zero,
    One,
    Optional,
    ZeroOrMore,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Dest {
    Version,
    Alias,
    ShellLogger,
    InstantMode,
    Help,
    Yes,
    Repeat,
    Debug,
    ForceCommand,
    Command,
}

struct ActionDef {
    dest: Dest,
    options: &'static [&'static str],
    nargs: Nargs,
}

const ACTIONS: &[ActionDef] = &[
    ActionDef { dest: Dest::Version, options: &["-v", "--version"], nargs: Nargs::Zero },
    ActionDef { dest: Dest::Alias, options: &["-a", "--alias"], nargs: Nargs::Optional },
    ActionDef { dest: Dest::ShellLogger, options: &["-l", "--shell-logger"], nargs: Nargs::One },
    ActionDef { dest: Dest::InstantMode, options: &["--enable-experimental-instant-mode"], nargs: Nargs::Zero },
    ActionDef { dest: Dest::Help, options: &["-h", "--help"], nargs: Nargs::Zero },
    ActionDef { dest: Dest::Yes, options: &["-y", "--yes", "--yeah", "--hard"], nargs: Nargs::Zero },
    ActionDef { dest: Dest::Repeat, options: &["-r", "--repeat"], nargs: Nargs::Zero },
    ActionDef { dest: Dest::Debug, options: &["-d", "--debug"], nargs: Nargs::Zero },
    ActionDef { dest: Dest::ForceCommand, options: &["--force-command"], nargs: Nargs::One },
    ActionDef { dest: Dest::Command, options: &[], nargs: Nargs::ZeroOrMore },
];

const COMMAND_ACTION: usize = 9;

/// Help entries in `add_argument` order (`--force-command` is suppressed).
const HELP: &[(usize, &str, &str)] = &[
    (0, "-v, --version", "show program's version number and exit"),
    (1, "-a [ALIAS], --alias [ALIAS]", "[custom-alias-name] prints alias for current shell"),
    (2, "-l SHELL_LOGGER, --shell-logger SHELL_LOGGER", "log shell output to the file"),
    (3, "--enable-experimental-instant-mode", "enable experimental instant mode, use on your own risk"),
    (4, "-h, --help", "show this help message and exit"),
    (5, "-y, --yes, --yeah, --hard", "execute fixed command without confirmation"),
    (6, "-r, --repeat", "repeat on failure"),
    (7, "-d, --debug", "enable debug output"),
];

const USAGE_OPT_PARTS: &[&str] =
    &["[-v]", "[-a [ALIAS]]", "[-l SHELL_LOGGER]", "[--enable-experimental-instant-mode]", "[-h]", "[-y | -r]", "[-d]"];
const USAGE_POS_PARTS: &[&str] = &["[command ...]"];
const PROG: &str = "thefuck";

/// A parse error: `parser.error(message)` prints usage and exits with 2.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ParseError(pub String);

/// `(action, option_string, sep, explicit_arg)`; `action` is `None` for an unknown option.
type OptionTuple = (Option<usize>, String, Option<String>, Option<String>);

fn action_name(index: usize) -> String {
    ACTIONS[index].options.join("/")
}

fn argument_error(index: usize, message: &str) -> ParseError {
    ParseError(format!("argument {}: {}", action_name(index), message))
}

fn option_strings() -> impl Iterator<Item = (usize, &'static str)> {
    ACTIONS.iter().enumerate().flat_map(|(i, a)| a.options.iter().map(move |o| (i, *o)))
}

fn find_option(option: &str) -> Option<usize> {
    option_strings().find(|(_, o)| *o == option).map(|(i, _)| i)
}

fn is_prefix_char(c: Option<char>) -> bool {
    c == Some('-')
}

fn parse_optional(arg_string: &str) -> Result<Option<OptionTuple>, ParseError> {
    if arg_string.is_empty() || !arg_string.starts_with('-') {
        return Ok(None);
    }
    if let Some(action) = find_option(arg_string) {
        return Ok(Some((Some(action), arg_string.to_string(), None, None)));
    }
    if arg_string.chars().count() == 1 {
        return Ok(None);
    }
    if let Some((option_string, explicit_arg)) = arg_string.split_once('=')
        && let Some(action) = find_option(option_string)
    {
        return Ok(Some((Some(action), option_string.to_string(), Some("=".into()), Some(explicit_arg.to_string()))));
    }
    let option_tuples = get_option_tuples(arg_string);
    if option_tuples.len() > 1 {
        let options = option_tuples.iter().map(|t| t.1.as_str()).collect::<Vec<_>>().join(", ");
        return Err(ParseError(format!("ambiguous option: {arg_string} could match {options}")));
    } else if let Some(tuple) = option_tuples.into_iter().next() {
        return Ok(Some(tuple));
    }
    if pyre::match_(r"^-\d+$|^-\d*\.\d+$", arg_string).is_some() {
        return Ok(None);
    }
    if arg_string.contains(' ') {
        return Ok(None);
    }
    Ok(Some((None, arg_string.to_string(), None, None)))
}

fn get_option_tuples(option_string: &str) -> Vec<OptionTuple> {
    let mut chars = option_string.chars();
    let (first, second) = (chars.next(), chars.next());
    let mut result = Vec::new();
    if is_prefix_char(first) && is_prefix_char(second) {
        let (option_prefix, sep, explicit_arg) = match option_string.split_once('=') {
            Some((prefix, arg)) => (prefix, Some("=".to_string()), Some(arg.to_string())),
            None => (option_string, None, None),
        };
        for (action, candidate) in option_strings() {
            if candidate.starts_with(option_prefix) {
                result.push((Some(action), candidate.to_string(), sep.clone(), explicit_arg.clone()));
            }
        }
    } else {
        let short_option_prefix: String = option_string.chars().take(2).collect();
        let short_explicit_arg: String = option_string.chars().skip(2).collect();
        for (action, candidate) in option_strings() {
            if candidate == short_option_prefix {
                result.push((
                    Some(action),
                    candidate.to_string(),
                    Some(String::new()),
                    Some(short_explicit_arg.clone()),
                ));
            } else if candidate.starts_with(option_string) {
                result.push((Some(action), candidate.to_string(), None, None));
            }
        }
    }
    result
}

/// `_match_argument` for an optional action against the pattern string.
fn match_argument(action: usize, pattern: &str) -> Result<usize, ParseError> {
    let starts_with_arg = pattern.starts_with('A');
    match ACTIONS[action].nargs {
        Nargs::Zero => Ok(0),
        Nargs::One if starts_with_arg => Ok(1),
        Nargs::One => Err(argument_error(action, "expected one argument")),
        Nargs::Optional => Ok(usize::from(starts_with_arg)),
        Nargs::ZeroOrMore => Ok(pattern.chars().take_while(|c| *c == 'A' || *c == '-').count()),
    }
}

struct State<'a> {
    arg_strings: &'a [String],
    pattern: Vec<char>,
    option_indices: Vec<(usize, OptionTuple)>,
    args: Arguments,
    seen_non_default: Vec<usize>,
    positionals_left: bool,
    extras: Vec<String>,
    alias_const: String,
}

impl State<'_> {
    fn pattern_from(&self, start: usize) -> String {
        self.pattern.iter().skip(start).collect()
    }

    fn option_at(&self, index: usize) -> Option<&OptionTuple> {
        self.option_indices.iter().find(|(i, _)| *i == index).map(|(_, t)| t)
    }

    fn take_action(&mut self, action: usize, mut values: Vec<String>) -> Result<(), ParseError> {
        let def = &ACTIONS[action];
        if def.dest == Dest::Command
            && let Some(pos) = values.iter().position(|v| v == "--")
        {
            values.remove(pos);
        }
        self.seen_non_default.push(action);
        let conflicts: &[usize] = match def.dest {
            Dest::Yes => &[6],
            Dest::Repeat => &[5],
            _ => &[],
        };
        for conflict in conflicts {
            if self.seen_non_default.contains(conflict) {
                return Err(argument_error(action, &format!("not allowed with argument {}", action_name(*conflict))));
            }
        }
        let single = || values.first().cloned().unwrap_or_default();
        match def.dest {
            Dest::Version => self.args.version = true,
            Dest::Alias => self.args.alias = Some(if values.is_empty() { self.alias_const.clone() } else { single() }),
            Dest::ShellLogger => self.args.shell_logger = Some(single()),
            Dest::InstantMode => self.args.enable_experimental_instant_mode = true,
            Dest::Help => self.args.help = true,
            Dest::Yes => self.args.yes = true,
            Dest::Repeat => self.args.repeat = true,
            Dest::Debug => self.args.debug = true,
            Dest::ForceCommand => self.args.force_command = Some(single()),
            Dest::Command => self.args.command = values,
        }
        Ok(())
    }

    fn consume_optional(&mut self, start_index: usize) -> Result<usize, ParseError> {
        let (mut action, mut option_string, mut sep, mut explicit_arg) =
            self.option_at(start_index).cloned().expect("index is an option");
        let mut action_tuples: Vec<(usize, Vec<String>)> = Vec::new();
        let stop;
        loop {
            let Some(current) = action else {
                self.extras.push(self.arg_strings[start_index].clone());
                return Ok(start_index + 1);
            };
            if let Some(explicit) = explicit_arg.clone() {
                let arg_count = match_argument(current, "A")?;
                let second = option_string.chars().nth(1);
                if arg_count == 0 && !is_prefix_char(second) && !explicit.is_empty() {
                    if sep.as_deref().is_some_and(|s| !s.is_empty()) || is_prefix_char(explicit.chars().next()) {
                        return Err(argument_error(
                            current,
                            &format!("ignored explicit argument {}", str_repr(&explicit)),
                        ));
                    }
                    action_tuples.push((current, Vec::new()));
                    let first_char = option_string.chars().next().expect("non-empty option");
                    let mut rest = explicit.chars();
                    let next_char = rest.next().expect("non-empty explicit argument");
                    option_string = format!("{first_char}{next_char}");
                    if let Some(next_action) = find_option(&option_string) {
                        action = Some(next_action);
                        let remaining: String = rest.collect();
                        if remaining.is_empty() {
                            sep = None;
                            explicit_arg = None;
                        } else if let Some(stripped) = remaining.strip_prefix('=') {
                            sep = Some("=".into());
                            explicit_arg = Some(stripped.to_string());
                        } else {
                            sep = Some(String::new());
                            explicit_arg = Some(remaining);
                        }
                    } else {
                        self.extras.push(format!("{first_char}{explicit}"));
                        stop = start_index + 1;
                        break;
                    }
                } else if arg_count == 1 {
                    stop = start_index + 1;
                    action_tuples.push((current, vec![explicit]));
                    break;
                } else {
                    return Err(argument_error(current, &format!("ignored explicit argument {}", str_repr(&explicit))));
                }
            } else {
                let start = start_index + 1;
                let arg_count = match_argument(current, &self.pattern_from(start))?;
                stop = start + arg_count;
                action_tuples.push((current, self.arg_strings[start..stop].to_vec()));
                break;
            }
        }
        for (action, args) in action_tuples {
            self.take_action(action, args)?;
        }
        Ok(stop)
    }

    fn consume_positionals(&mut self, start_index: usize) -> Result<usize, ParseError> {
        if !self.positionals_left {
            return Ok(start_index);
        }
        let count = match_argument(COMMAND_ACTION, &self.pattern_from(start_index))?;
        let args = self.arg_strings[start_index..start_index + count].to_vec();
        self.take_action(COMMAND_ACTION, args)?;
        self.positionals_left = false;
        Ok(start_index + count)
    }
}

/// `parser.parse_args(args)` (without the program name).
pub fn parse_args(arg_strings: &[String]) -> Result<Arguments, ParseError> {
    let mut pattern = Vec::new();
    let mut option_indices = Vec::new();
    let mut after_double_dash = false;
    for (i, arg_string) in arg_strings.iter().enumerate() {
        if after_double_dash {
            pattern.push('A');
        } else if arg_string == "--" {
            pattern.push('-');
            after_double_dash = true;
        } else {
            match parse_optional(arg_string)? {
                None => pattern.push('A'),
                Some(tuple) => {
                    option_indices.push((i, tuple));
                    pattern.push('O');
                }
            }
        }
    }

    let mut state = State {
        arg_strings,
        pattern,
        option_indices,
        args: Arguments::default(),
        seen_non_default: Vec::new(),
        positionals_left: true,
        extras: Vec::new(),
        alias_const: get_alias(),
    };

    let max_option_string_index = state.option_indices.iter().map(|(i, _)| *i as isize).max().unwrap_or(-1);
    let mut start_index = 0usize;
    while (start_index as isize) <= max_option_string_index {
        let next_option_string_index = state
            .option_indices
            .iter()
            .map(|(i, _)| *i)
            .filter(|i| *i >= start_index)
            .min()
            .expect("an option remains");
        if start_index != next_option_string_index {
            let positionals_end_index = state.consume_positionals(start_index)?;
            if positionals_end_index > start_index {
                start_index = positionals_end_index;
                continue;
            }
            start_index = positionals_end_index;
        }
        if state.option_at(start_index).is_none() {
            state.extras.extend(arg_strings[start_index..next_option_string_index].iter().cloned());
            start_index = next_option_string_index;
        }
        start_index = state.consume_optional(start_index)?;
    }
    let stop_index = state.consume_positionals(start_index)?;
    state.extras.extend(arg_strings[stop_index..].iter().cloned());

    if !state.extras.is_empty() {
        return Err(ParseError(format!("unrecognized arguments: {}", state.extras.join(" "))));
    }
    Ok(state.args)
}

/// `Parser._prepare_arguments`
pub fn prepare_arguments(argv: &[String]) -> Vec<String> {
    if let Some(index) = argv.iter().position(|a| a == ARGUMENT_PLACEHOLDER) {
        let mut result = argv[index + 1..].to_vec();
        result.push("--".into());
        result.extend_from_slice(&argv[..index]);
        result
    } else if !argv.is_empty() && !argv[0].starts_with('-') && argv[0] != "--" {
        let mut result = vec!["--".to_string()];
        result.extend_from_slice(argv);
        result
    } else {
        argv.to_vec()
    }
}

// ---------------------------------------------------------------------------
// help formatting
// ---------------------------------------------------------------------------

/// `textwrap.wrap(text, width)` with the default options.
fn textwrap_wrap(text: &str, width: usize) -> Vec<String> {
    const WORDSEP: &str = concat!(
        r"([\t\n\x0b\x0c\r ]+",
        r#"|(?<=[\w!"'&.,?])-{2,}(?=\w)"#,
        r"|[^\t\n\x0b\x0c\r ]+?(?:-(?:(?<=[^\d\W]{2}-)|(?<=[^\d\W]-[^\d\W]-))(?=[^\d\W]-?[^\d\W])",
        r#"|(?=[\t\n\x0b\x0c\r ]|\Z)|(?<=[\w!"'&.,?])(?=-{2,}\w)))"#
    );
    let mut chunks: Vec<String> =
        pyre::split(WORDSEP, text, 0).into_iter().flatten().filter(|c| !c.is_empty()).collect();
    chunks.reverse();
    let len = |s: &str| s.chars().count();
    let mut lines = Vec::new();
    while !chunks.is_empty() {
        let mut cur_line: Vec<String> = Vec::new();
        let mut cur_len = 0;
        if crate::pystr::strip(chunks.last().expect("non-empty")).is_empty() && !lines.is_empty() {
            chunks.pop();
        }
        while let Some(chunk) = chunks.last() {
            let l = len(chunk);
            if cur_len + l <= width {
                cur_len += l;
                cur_line.push(chunks.pop().expect("checked"));
            } else {
                break;
            }
        }
        if chunks.last().is_some_and(|c| len(c) > width) {
            let space_left = if width < 1 { 1 } else { width - cur_len };
            let chunk: Vec<char> = chunks.last().expect("checked").chars().collect();
            let mut end = space_left;
            if chunk.len() > space_left
                && let Some(hyphen) = chunk[..space_left].iter().rposition(|c| *c == '-')
                && hyphen > 0
                && chunk[..hyphen].iter().any(|c| *c != '-')
            {
                end = hyphen + 1;
            }
            cur_line.push(chunk[..end].iter().collect());
            *chunks.last_mut().expect("checked") = chunk[end..].iter().collect();
        }
        if cur_line.last().is_some_and(|c| crate::pystr::strip(c).is_empty()) {
            cur_line.pop();
        }
        if !cur_line.is_empty() {
            lines.push(cur_line.concat());
        }
    }
    lines
}

struct HelpFormatter {
    width: isize,
    max_help_position: isize,
}

impl HelpFormatter {
    fn new() -> Self {
        let width = crate::system::get_terminal_columns() as isize - 2;
        HelpFormatter { width, max_help_position: 24.min((width - 20).max(4)) }
    }

    fn format_usage(&self) -> String {
        let prefix = "usage: ";
        let opt_usage = USAGE_OPT_PARTS.join(" ");
        let pos_usage = USAGE_POS_PARTS.join(" ");
        let usage = format!("{PROG} {opt_usage} {pos_usage}");
        let text_width = self.width;
        if (prefix.len() + usage.len()) as isize <= text_width {
            return format!("{prefix}{usage}\n\n");
        }
        let get_lines = |parts: &[&str], indent: &str, prefix: Option<&str>| -> Vec<String> {
            let mut lines: Vec<String> = Vec::new();
            let mut line: Vec<&str> = Vec::new();
            let mut line_len = match prefix {
                Some(p) => p.len() as isize - 1,
                None => indent.len() as isize - 1,
            };
            for part in parts {
                if line_len + 1 + part.len() as isize > text_width && !line.is_empty() {
                    lines.push(format!("{indent}{}", line.join(" ")));
                    line.clear();
                    line_len = indent.len() as isize - 1;
                }
                line.push(part);
                line_len += part.len() as isize + 1;
            }
            if !line.is_empty() {
                lines.push(format!("{indent}{}", line.join(" ")));
            }
            if prefix.is_some() {
                lines[0] = lines[0][indent.len()..].to_string();
            }
            lines
        };
        let lines: Vec<String> = if (prefix.len() + PROG.len()) as f64 <= 0.75 * text_width as f64 {
            let indent = " ".repeat(prefix.len() + PROG.len() + 1);
            let mut parts = vec![PROG];
            parts.extend_from_slice(USAGE_OPT_PARTS);
            let mut lines = get_lines(&parts, &indent, Some(prefix));
            lines.extend(get_lines(USAGE_POS_PARTS, &indent, None));
            lines
        } else {
            let indent = " ".repeat(prefix.len());
            let mut parts: Vec<&str> = USAGE_OPT_PARTS.to_vec();
            parts.extend_from_slice(USAGE_POS_PARTS);
            let mut lines = get_lines(&parts, &indent, None);
            if lines.len() > 1 {
                lines = get_lines(USAGE_OPT_PARTS, &indent, None);
                lines.extend(get_lines(USAGE_POS_PARTS, &indent, None));
            }
            let mut all = vec![PROG.to_string()];
            all.extend(lines);
            all
        };
        format!("{prefix}{}\n\n", lines.join("\n"))
    }

    fn format_action(&self, header: &str, help: &str, action_max_length: isize) -> String {
        let current_indent = 2isize;
        let help_position = (action_max_length + 2).min(self.max_help_position);
        let help_width = (self.width - help_position).max(11) as usize;
        let action_width = help_position - current_indent - 2;
        let indent = " ".repeat(current_indent as usize);
        let (mut out, indent_first) = if header.chars().count() as isize <= action_width {
            (format!("{indent}{header:<width$}  ", width = action_width as usize), 0)
        } else {
            (format!("{indent}{header}\n"), help_position as usize)
        };
        let collapsed = pyre::sub("[ \t\n\r\x0b\x0c]+", " ", help);
        let help_lines = textwrap_wrap(crate::pystr::strip(&collapsed), help_width);
        if let Some(first) = help_lines.first() {
            out.push_str(&format!("{}{first}\n", " ".repeat(indent_first)));
            for line in &help_lines[1..] {
                out.push_str(&format!("{}{line}\n", " ".repeat(help_position as usize)));
            }
        }
        out
    }

    fn format_help(&self) -> String {
        let action_max_length = std::iter::once("command")
            .chain(HELP.iter().map(|(_, h, _)| *h))
            .map(|h| h.chars().count() as isize + 2)
            .max()
            .unwrap_or(0);
        let mut help = self.format_usage();
        help.push_str("\npositional arguments:\n");
        help.push_str(&self.format_action("command", "command that should be fixed", action_max_length));
        help.push_str("\n\noptions:\n");
        for (_, header, text) in HELP {
            help.push_str(&self.format_action(header, text, action_max_length));
        }
        help.push('\n');
        let help = pyre::sub(r"\n\n\n+", "\n\n", &help);
        format!("{}\n", crate::pystr::strip_chars(&help, "\n"))
    }
}

/// Argument parser that handles our special placeholder.
pub struct Parser;

impl Parser {
    pub fn new() -> Self {
        Parser
    }

    /// `parser.parse(argv)`; `argv` includes the program name.
    pub fn parse(&self, argv: &[String]) -> Result<Arguments, ParseError> {
        parse_args(&prepare_arguments(argv.get(1..).unwrap_or(&[])))
    }

    pub fn format_usage(&self) -> String {
        let usage = HelpFormatter::new().format_usage();
        format!("{}\n", crate::pystr::strip_chars(&usage, "\n"))
    }

    pub fn format_help(&self) -> String {
        HelpFormatter::new().format_help()
    }

    pub fn print_usage(&self) {
        output::stderr(&self.format_usage());
    }

    pub fn print_help(&self) {
        output::stderr(&self.format_help());
    }

    /// `parser.error(message)` output; the caller exits with status 2.
    pub fn print_error(&self, error: &ParseError) {
        self.print_usage();
        output::stderr(&format!("{PROG}: error: {}\n", error.0));
    }
}

impl Default for Parser {
    fn default() -> Self {
        Parser::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::*;

    fn args(items: &[&str]) -> Vec<String> {
        items.iter().map(|s| s.to_string()).collect()
    }

    fn parse(argv: &[&str]) -> Arguments {
        Parser::new().parse(&args(argv)).unwrap()
    }

    fn default_args() -> Arguments {
        Arguments { command: vec![], ..Default::default() }
    }

    #[test]
    fn test_parse() {
        let a = |f: &dyn Fn(&mut Arguments)| {
            let mut x = default_args();
            f(&mut x);
            x
        };
        let cases: Vec<(Vec<&str>, Arguments)> = vec![
            (vec!["thefuck"], default_args()),
            (vec!["thefuck", "-a"], a(&|x| x.alias = Some("fuck".into()))),
            (
                vec!["thefuck", "--alias", "--enable-experimental-instant-mode"],
                a(&|x| {
                    x.alias = Some("fuck".into());
                    x.enable_experimental_instant_mode = true;
                }),
            ),
            (vec!["thefuck", "-a", "fix"], a(&|x| x.alias = Some("fix".into()))),
            (
                vec!["thefuck", "git", "branch", ARGUMENT_PLACEHOLDER, "-y"],
                a(&|x| {
                    x.command = vec!["git".into(), "branch".into()];
                    x.yes = true;
                }),
            ),
            (
                vec!["thefuck", "git", "branch", "-a", ARGUMENT_PLACEHOLDER, "-y"],
                a(&|x| {
                    x.command = vec!["git".into(), "branch".into(), "-a".into()];
                    x.yes = true;
                }),
            ),
            (vec!["thefuck", ARGUMENT_PLACEHOLDER, "-v"], a(&|x| x.version = true)),
            (vec!["thefuck", ARGUMENT_PLACEHOLDER, "--help"], a(&|x| x.help = true)),
            (
                vec!["thefuck", "git", "branch", "-a", ARGUMENT_PLACEHOLDER, "-y", "-d"],
                a(&|x| {
                    x.command = vec!["git".into(), "branch".into(), "-a".into()];
                    x.yes = true;
                    x.debug = true;
                }),
            ),
            (
                vec!["thefuck", "git", "branch", "-a", ARGUMENT_PLACEHOLDER, "-r", "-d"],
                a(&|x| {
                    x.command = vec!["git".into(), "branch".into(), "-a".into()];
                    x.repeat = true;
                    x.debug = true;
                }),
            ),
            (vec!["thefuck", "-l", "/tmp/log"], a(&|x| x.shell_logger = Some("/tmp/log".into()))),
            (vec!["thefuck", "--shell-logger", "/tmp/log"], a(&|x| x.shell_logger = Some("/tmp/log".into()))),
        ];
        for (argv, expected) in cases {
            assert_eq!(parse(&argv), expected, "{argv:?}");
        }
    }

    #[test]
    fn option_forms() {
        assert_eq!(parse(&["thefuck", "-afix"]).alias.as_deref(), Some("fix"));
        assert_eq!(parse(&["thefuck", "--alias=fix"]).alias.as_deref(), Some("fix"));
        assert_eq!(parse(&["thefuck", "--ali=fix"]).alias.as_deref(), Some("fix"));
        assert_eq!(parse(&["thefuck", "--alias="]).alias.as_deref(), Some(""));
        assert!(parse(&["thefuck", "--e"]).enable_experimental_instant_mode);
        let combined = parse(&["thefuck", "-yd"]);
        assert!(combined.yes && combined.debug);
        assert_eq!(parse(&["thefuck", "--force-command", "git brnch"]).force_command.as_deref(), Some("git brnch"));
        assert_eq!(parse(&["thefuck", "-d", "ls"]).command, vec!["ls"]);
        assert_eq!(parse(&["thefuck", "ls", "-d"]).command, vec!["ls", "-d"]);
        assert_eq!(parse(&["thefuck", "-d", "--", "-1"]).command, vec!["-1"]);
    }

    fn error(argv: &[&str]) -> String {
        Parser::new().parse(&args(argv)).unwrap_err().0
    }

    #[test]
    fn errors_match_argparse() {
        assert_eq!(
            error(&["thefuck", "-y", "-r"]),
            "argument -r/--repeat: not allowed with argument -y/--yes/--yeah/--hard"
        );
        assert_eq!(error(&["thefuck", "--foo"]), "unrecognized arguments: --foo");
        assert_eq!(error(&["thefuck", "-l"]), "argument -l/--shell-logger: expected one argument");
        assert_eq!(error(&["thefuck", "--h"]), "ambiguous option: --h could match --help, --hard");
        assert_eq!(error(&["thefuck", "--yes=1"]), "argument -y/--yes/--yeah/--hard: ignored explicit argument '1'");
        assert_eq!(error(&["thefuck", "-y=1"]), "argument -y/--yes/--yeah/--hard: ignored explicit argument '1'");
        assert_eq!(error(&["thefuck", "-ver"]), "unrecognized arguments: -er");
    }

    fn py_repr(args: &Arguments) -> String {
        let opt = |v: &Option<String>| v.as_ref().map(|s| str_repr(s)).unwrap_or_else(|| "None".into());
        let b = |v: bool| if v { "True" } else { "False" };
        let command = args.command.iter().map(|c| str_repr(c)).collect::<Vec<_>>().join(", ");
        format!(
            "[('alias', {}), ('command', [{}]), ('debug', {}), ('enable_experimental_instant_mode', {}), ('force_command', {}), ('help', {}), ('repeat', {}), ('shell_logger', {}), ('version', {}), ('yes', {})]",
            opt(&args.alias),
            command,
            b(args.debug),
            b(args.enable_experimental_instant_mode),
            opt(&args.force_command),
            b(args.help),
            b(args.repeat),
            opt(&args.shell_logger),
            b(args.version),
            b(args.yes)
        )
    }

    /// Output of the original `Parser().parse` (Python 3.11.18) for the same argv.
    const PYTHON_REFERENCE: &[(&[&str], &str)] = &[
        (
            &["-d", "ls", "-y"],
            r#"[('alias', None), ('command', ['ls']), ('debug', True), ('enable_experimental_instant_mode', False), ('force_command', None), ('help', False), ('repeat', False), ('shell_logger', None), ('version', False), ('yes', True)]"#,
        ),
        (
            &["-y", "-r"],
            r#"EXIT 2 'thefuck: error: argument -r/--repeat: not allowed with argument -y/--yes/--yeah/--hard'"#,
        ),
        (&["--foo"], r#"EXIT 2 'thefuck: error: unrecognized arguments: --foo'"#),
        (&["-l"], r#"EXIT 2 'thefuck: error: argument -l/--shell-logger: expected one argument'"#),
        (&["--h"], r#"EXIT 2 'thefuck: error: ambiguous option: --h could match --help, --hard'"#),
        (&["--yes=1"], r#"EXIT 2 "thefuck: error: argument -y/--yes/--yeah/--hard: ignored explicit argument '1'""#),
        (&["-y=1"], r#"EXIT 2 "thefuck: error: argument -y/--yes/--yeah/--hard: ignored explicit argument '1'""#),
        (&["-ver"], r#"EXIT 2 'thefuck: error: unrecognized arguments: -er'"#),
        (
            &["-afix"],
            r#"[('alias', 'fix'), ('command', []), ('debug', False), ('enable_experimental_instant_mode', False), ('force_command', None), ('help', False), ('repeat', False), ('shell_logger', None), ('version', False), ('yes', False)]"#,
        ),
        (
            &["--alias=fix"],
            r#"[('alias', 'fix'), ('command', []), ('debug', False), ('enable_experimental_instant_mode', False), ('force_command', None), ('help', False), ('repeat', False), ('shell_logger', None), ('version', False), ('yes', False)]"#,
        ),
        (
            &["--ali=fix"],
            r#"[('alias', 'fix'), ('command', []), ('debug', False), ('enable_experimental_instant_mode', False), ('force_command', None), ('help', False), ('repeat', False), ('shell_logger', None), ('version', False), ('yes', False)]"#,
        ),
        (
            &["--alias="],
            r#"[('alias', ''), ('command', []), ('debug', False), ('enable_experimental_instant_mode', False), ('force_command', None), ('help', False), ('repeat', False), ('shell_logger', None), ('version', False), ('yes', False)]"#,
        ),
        (
            &["--e"],
            r#"[('alias', None), ('command', []), ('debug', False), ('enable_experimental_instant_mode', True), ('force_command', None), ('help', False), ('repeat', False), ('shell_logger', None), ('version', False), ('yes', False)]"#,
        ),
        (
            &["-yd"],
            r#"[('alias', None), ('command', []), ('debug', True), ('enable_experimental_instant_mode', False), ('force_command', None), ('help', False), ('repeat', False), ('shell_logger', None), ('version', False), ('yes', True)]"#,
        ),
        (
            &["-d", "--", "-1"],
            r#"[('alias', None), ('command', ['-1']), ('debug', True), ('enable_experimental_instant_mode', False), ('force_command', None), ('help', False), ('repeat', False), ('shell_logger', None), ('version', False), ('yes', False)]"#,
        ),
        (
            &["ls", "-d"],
            r#"[('alias', None), ('command', ['ls', '-d']), ('debug', False), ('enable_experimental_instant_mode', False), ('force_command', None), ('help', False), ('repeat', False), ('shell_logger', None), ('version', False), ('yes', False)]"#,
        ),
        (
            &["-d", "ls"],
            r#"[('alias', None), ('command', ['ls']), ('debug', True), ('enable_experimental_instant_mode', False), ('force_command', None), ('help', False), ('repeat', False), ('shell_logger', None), ('version', False), ('yes', False)]"#,
        ),
        (
            &["-a", "x", "y"],
            r#"[('alias', 'x'), ('command', ['y']), ('debug', False), ('enable_experimental_instant_mode', False), ('force_command', None), ('help', False), ('repeat', False), ('shell_logger', None), ('version', False), ('yes', False)]"#,
        ),
        (
            &["-l", "a", "b", "-d"],
            r#"[('alias', None), ('command', ['b']), ('debug', True), ('enable_experimental_instant_mode', False), ('force_command', None), ('help', False), ('repeat', False), ('shell_logger', 'a'), ('version', False), ('yes', False)]"#,
        ),
        (&["--force-command"], r#"EXIT 2 'thefuck: error: argument --force-command: expected one argument'"#),
        (
            &["-y", "-d", "-y"],
            r#"[('alias', None), ('command', []), ('debug', True), ('enable_experimental_instant_mode', False), ('force_command', None), ('help', False), ('repeat', False), ('shell_logger', None), ('version', False), ('yes', True)]"#,
        ),
        (
            &["-r", "--yes"],
            r#"EXIT 2 'thefuck: error: argument -y/--yes/--yeah/--hard: not allowed with argument -r/--repeat'"#,
        ),
        (
            &["-1"],
            r#"[('alias', None), ('command', ['-1']), ('debug', False), ('enable_experimental_instant_mode', False), ('force_command', None), ('help', False), ('repeat', False), ('shell_logger', None), ('version', False), ('yes', False)]"#,
        ),
        (
            &["-x y"],
            r#"[('alias', None), ('command', ['-x y']), ('debug', False), ('enable_experimental_instant_mode', False), ('force_command', None), ('help', False), ('repeat', False), ('shell_logger', None), ('version', False), ('yes', False)]"#,
        ),
        (
            &["git", "b", "THEFUCK_ARGUMENT_PLACEHOLDER", "-y", "-d"],
            r#"[('alias', None), ('command', ['git', 'b']), ('debug', True), ('enable_experimental_instant_mode', False), ('force_command', None), ('help', False), ('repeat', False), ('shell_logger', None), ('version', False), ('yes', True)]"#,
        ),
        (
            &["-dafoo"],
            r#"[('alias', 'foo'), ('command', []), ('debug', True), ('enable_experimental_instant_mode', False), ('force_command', None), ('help', False), ('repeat', False), ('shell_logger', None), ('version', False), ('yes', False)]"#,
        ),
        (
            &["-ad"],
            r#"[('alias', 'd'), ('command', []), ('debug', False), ('enable_experimental_instant_mode', False), ('force_command', None), ('help', False), ('repeat', False), ('shell_logger', None), ('version', False), ('yes', False)]"#,
        ),
        (
            &["-", "x"],
            r#"[('alias', None), ('command', ['-', 'x']), ('debug', False), ('enable_experimental_instant_mode', False), ('force_command', None), ('help', False), ('repeat', False), ('shell_logger', None), ('version', False), ('yes', False)]"#,
        ),
        (&["--debug=x"], r#"EXIT 2 "thefuck: error: argument -d/--debug: ignored explicit argument 'x'""#),
        (
            &["-vh"],
            r#"[('alias', None), ('command', []), ('debug', False), ('enable_experimental_instant_mode', False), ('force_command', None), ('help', True), ('repeat', False), ('shell_logger', None), ('version', True), ('yes', False)]"#,
        ),
        (
            &["--repeat", "--yeah"],
            r#"EXIT 2 'thefuck: error: argument -y/--yes/--yeah/--hard: not allowed with argument -r/--repeat'"#,
        ),
    ];

    #[test]
    fn matches_python_reference() {
        for (argv, expected) in PYTHON_REFERENCE {
            let mut full = vec!["thefuck"];
            full.extend_from_slice(argv);
            let got = match Parser::new().parse(&args(&full)) {
                Ok(parsed) => py_repr(&parsed),
                Err(e) => format!("EXIT 2 {}", str_repr(&format!("thefuck: error: {}", e.0))),
            };
            assert_eq!(got, *expected, "{argv:?}");
        }
    }

    const HELP_80: &str = "usage: thefuck [-v] [-a [ALIAS]] [-l SHELL_LOGGER]
               [--enable-experimental-instant-mode] [-h] [-y | -r] [-d]
               [command ...]

positional arguments:
  command               command that should be fixed

options:
  -v, --version         show program's version number and exit
  -a [ALIAS], --alias [ALIAS]
                        [custom-alias-name] prints alias for current shell
  -l SHELL_LOGGER, --shell-logger SHELL_LOGGER
                        log shell output to the file
  --enable-experimental-instant-mode
                        enable experimental instant mode, use on your own risk
  -h, --help            show this help message and exit
  -y, --yes, --yeah, --hard
                        execute fixed command without confirmation
  -r, --repeat          repeat on failure
  -d, --debug           enable debug output
";

    #[test]
    fn help_matches_python_at_80_columns() {
        set_env("COLUMNS", "80");
        assert_eq!(Parser::new().format_help(), HELP_80);
        assert_eq!(
            Parser::new().format_usage(),
            "usage: thefuck [-v] [-a [ALIAS]] [-l SHELL_LOGGER]\n               [--enable-experimental-instant-mode] [-h] [-y | -r] [-d]\n               [command ...]\n"
        );
    }

    #[test]
    fn wide_usage_is_single_line() {
        set_env("COLUMNS", "200");
        assert_eq!(
            Parser::new().format_usage(),
            "usage: thefuck [-v] [-a [ALIAS]] [-l SHELL_LOGGER] [--enable-experimental-instant-mode] [-h] [-y | -r] [-d] [command ...]\n"
        );
    }

    #[test]
    fn textwrap_breaks_on_hyphens() {
        assert_eq!(
            textwrap_wrap("[custom-alias-name] prints alias", 12),
            vec!["[custom-", "alias-name]", "prints alias"]
        );
        assert_eq!(textwrap_wrap("abcdefghij", 4), vec!["abcd", "efgh", "ij"]);
        assert_eq!(
            textwrap_wrap("[custom-alias-name] prints alias for current shell", 20),
            vec!["[custom-alias-name]", "prints alias for", "current shell"]
        );
        assert_eq!(
            textwrap_wrap("enable experimental instant mode, use on your own risk", 11),
            vec!["enable expe", "rimental", "instant", "mode, use", "on your own", "risk"]
        );
    }
}
