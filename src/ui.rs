//! Port of `thefuck/ui.py`.

use std::cell::RefCell;

use crate::conf::settings;
use crate::consts::{Action, Key};
use crate::logs;
use crate::output;
use crate::types::CorrectedCommand;
use crate::utils::get_alias;

thread_local! {
    static KEY_SOURCE: RefCell<Option<Box<dyn FnMut() -> Key>>> = RefCell::new(None);
}

/// Replaces `get_key` in the current thread (tests' `patch_get_key`).
pub fn set_key_source(source: impl FnMut() -> Key + 'static) {
    KEY_SOURCE.with(|k| *k.borrow_mut() = Some(Box::new(source)));
}

fn get_key() -> Key {
    let mocked = KEY_SOURCE.with(|k| k.borrow_mut().as_mut().map(|f| f()));
    mocked.unwrap_or_else(crate::system::get_key)
}

/// Yields actions for pressed keys (an endless iterator).
pub fn read_actions() -> impl Iterator<Item = Action> {
    std::iter::from_fn(|| {
        loop {
            let key = get_key();
            let action = match &key {
                Key::Up | Key::CtrlN => Some(Action::Previous),
                Key::Down | Key::CtrlP => Some(Action::Next),
                Key::CtrlC => Some(Action::Abort),
                Key::Char(c) => match c.as_str() {
                    "k" | "e" => Some(Action::Previous),
                    "j" | "n" => Some(Action::Next),
                    "q" => Some(Action::Abort),
                    "\n" | "\r" => Some(Action::Select),
                    _ => None,
                },
            };
            if action.is_some() {
                return action;
            }
        }
    })
}

/// Helper for selecting a rule from the rules list.
pub struct CommandSelector<T, I: Iterator<Item = T>> {
    commands_gen: I,
    commands: Vec<T>,
    realised: bool,
    index: usize,
}

impl<T, I: Iterator<Item = T>> CommandSelector<T, I> {
    /// `None` when no command was produced (`NoRuleMatched`).
    pub fn new(mut commands: I) -> Option<Self> {
        let first = commands.next()?;
        Some(CommandSelector { commands_gen: commands, commands: vec![first], realised: false, index: 0 })
    }

    fn realise(&mut self) {
        if !self.realised {
            self.commands.extend(&mut self.commands_gen);
            self.realised = true;
        }
    }

    pub fn next(&mut self) {
        self.realise();
        self.index = (self.index + 1) % self.commands.len();
    }

    pub fn previous(&mut self) {
        self.realise();
        self.index = (self.index + self.commands.len() - 1) % self.commands.len();
    }

    pub fn value(&self) -> &T {
        &self.commands[self.index]
    }
}

/// Returns the first command when confirmation is disabled, `None` on ctrl+c,
/// or the selected command.
pub fn select_command(corrected_commands: impl Iterator<Item = CorrectedCommand>) -> Option<CorrectedCommand> {
    let Some(mut selector) = CommandSelector::new(corrected_commands) else {
        logs::failed(if get_alias() == "fuck" { "No fucks given" } else { "Nothing found" });
        return None;
    };

    if !settings().borrow().require_confirmation() {
        logs::show_corrected_command(selector.value());
        return Some(selector.value().clone());
    }

    logs::confirm_text(selector.value());

    for action in read_actions() {
        match action {
            Action::Select => {
                output::stderr("\n");
                return Some(selector.value().clone());
            }
            Action::Abort => {
                logs::failed("\nAborted");
                return None;
            }
            Action::Previous => {
                selector.previous();
                logs::confirm_text(selector.value());
            }
            Action::Next => {
                selector.next();
                logs::confirm_text(selector.value());
            }
        }
    }
    unreachable!("read_actions never ends")
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::consts::USER_COMMAND_MARK;
    use crate::testing::*;
    use crate::types::SideEffect;

    fn patch_get_key(keys: Vec<Key>) {
        let mut keys = keys.into_iter();
        set_key_source(move || keys.next().expect("StopIteration"));
    }

    #[test]
    fn test_read_actions() {
        patch_get_key(vec![
            Key::ch("\n"),
            Key::ch("\r"),
            Key::ch("x"),
            Key::ch("y"),
            Key::Up,
            Key::ch("k"),
            Key::Down,
            Key::ch("j"),
            Key::CtrlC,
            Key::ch("q"),
        ]);
        assert_eq!(
            read_actions().take(8).collect::<Vec<_>>(),
            vec![
                Action::Select,
                Action::Select,
                Action::Previous,
                Action::Previous,
                Action::Next,
                Action::Next,
                Action::Abort,
                Action::Abort
            ]
        );
    }

    #[test]
    fn colemak_and_ctrl_keys() {
        patch_get_key(vec![Key::ch("e"), Key::ch("n"), Key::CtrlN, Key::CtrlP]);
        assert_eq!(
            read_actions().take(4).collect::<Vec<_>>(),
            vec![Action::Previous, Action::Next, Action::Previous, Action::Next]
        );
    }

    #[test]
    fn test_command_selector() {
        let mut selector = CommandSelector::new([1, 2, 3].into_iter()).unwrap();
        assert_eq!(*selector.value(), 1);
        selector.next();
        assert_eq!(*selector.value(), 2);
        selector.next();
        assert_eq!(*selector.value(), 3);
        selector.next();
        assert_eq!(*selector.value(), 1);
        selector.previous();
        assert_eq!(*selector.value(), 3);
    }

    fn commands() -> Vec<CorrectedCommand> {
        vec![CorrectedCommand::new("ls", None, 100), CorrectedCommand::new("cd", None, 100)]
    }

    fn commands_with_side_effect() -> Vec<CorrectedCommand> {
        vec![
            CorrectedCommand::new("ls", Some(SideEffect::new("a", |_, _| {})), 100),
            CorrectedCommand::new("cd", Some(SideEffect::new("b", |_, _| {})), 100),
        ]
    }

    #[test]
    fn test_without_commands() {
        no_colors();
        capture();
        assert_eq!(select_command(std::iter::empty()), None);
        assert_eq!(capture(), (String::new(), "No fucks given\n".to_string()));
    }

    #[test]
    fn test_without_commands_custom_alias() {
        no_colors();
        set_env("TF_ALIAS", "oops");
        capture();
        assert_eq!(select_command(std::iter::empty()), None);
        assert_eq!(capture().1, "Nothing found\n");
    }

    #[test]
    fn test_without_confirmation() {
        no_colors();
        settings().borrow_mut().set("require_confirmation", false);
        capture();
        assert_eq!(select_command(commands().into_iter()), Some(commands()[0].clone()));
        assert_eq!(capture(), (String::new(), format!("{USER_COMMAND_MARK}ls\n")));
    }

    #[test]
    fn test_without_confirmation_with_side_effects() {
        no_colors();
        settings().borrow_mut().set("require_confirmation", false);
        let cmds = commands_with_side_effect();
        capture();
        assert_eq!(select_command(cmds.clone().into_iter()), Some(cmds[0].clone()));
        assert_eq!(capture(), (String::new(), format!("{USER_COMMAND_MARK}ls (+side effect)\n")));
    }

    #[test]
    fn test_with_confirmation() {
        no_colors();
        patch_get_key(vec![Key::ch("\n")]);
        capture();
        assert_eq!(select_command(commands().into_iter()), Some(commands()[0].clone()));
        assert_eq!(capture(), (String::new(), format!("{USER_COMMAND_MARK}\u{1b}[1K\rls [enter/↑/↓/ctrl+c]\n")));
    }

    #[test]
    fn test_with_confirmation_abort() {
        no_colors();
        patch_get_key(vec![Key::CtrlC]);
        capture();
        assert_eq!(select_command(commands().into_iter()), None);
        assert_eq!(
            capture(),
            (String::new(), format!("{USER_COMMAND_MARK}\u{1b}[1K\rls [enter/↑/↓/ctrl+c]\nAborted\n"))
        );
    }

    #[test]
    fn test_with_confirmation_with_side_effect() {
        no_colors();
        patch_get_key(vec![Key::ch("\n")]);
        let cmds = commands_with_side_effect();
        capture();
        assert_eq!(select_command(cmds.clone().into_iter()), Some(cmds[0].clone()));
        assert_eq!(
            capture(),
            (String::new(), format!("{USER_COMMAND_MARK}\u{1b}[1K\rls (+side effect) [enter/↑/↓/ctrl+c]\n"))
        );
    }

    #[test]
    fn test_with_confirmation_select_second() {
        no_colors();
        patch_get_key(vec![Key::Down, Key::ch("\n")]);
        capture();
        assert_eq!(select_command(commands().into_iter()), Some(commands()[1].clone()));
        let stderr =
            format!("{m}\u{1b}[1K\rls [enter/↑/↓/ctrl+c]{m}\u{1b}[1K\rcd [enter/↑/↓/ctrl+c]\n", m = USER_COMMAND_MARK);
        assert_eq!(capture(), (String::new(), stderr));
    }

    #[test]
    fn colored_confirm_text() {
        patch_get_key(vec![Key::ch("\n")]);
        capture();
        select_command(commands().into_iter());
        assert_eq!(
            capture().1,
            format!(
                "{USER_COMMAND_MARK}\u{1b}[1K\r\u{1b}[1mls\u{1b}[0m [\u{1b}[32menter\u{1b}[0m/\u{1b}[34m↑\u{1b}[0m/\u{1b}[34m↓\u{1b}[0m/\u{1b}[31mctrl+c\u{1b}[0m]\n"
            )
        );
    }
}
