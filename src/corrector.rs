//! Port of `thefuck/corrector.py`.

use std::collections::VecDeque;

use crate::logs;
use crate::rules::RULES;
use crate::types::{Command, CorrectedCommand, Rule, RuleDef};

/// Yields all enabled rules from `defs` (`get_loaded_rules`).
pub fn get_loaded_rules(defs: &[RuleDef]) -> Vec<Rule> {
    defs.iter().filter_map(Rule::from_def).filter(Rule::is_enabled).collect()
}

/// Returns all enabled rules sorted by priority (`get_rules`).
///
/// Bundled rules are ordered by file name like `sorted(path.glob('*.py'))`
/// before the stable sort by priority.
pub fn get_rules() -> Vec<Rule> {
    let mut defs: Vec<RuleDef> = RULES.to_vec();
    defs.sort_by_key(RuleDef::file_name);
    let mut rules = get_loaded_rules(&defs);
    rules.sort_by_key(|rule| rule.priority);
    rules
}

/// Lazily yields corrected commands of matching rules, like the generator
/// expression in `get_corrected_commands`.
pub struct CorrectedCommands {
    command: Command,
    rules: std::vec::IntoIter<Rule>,
    pending: VecDeque<CorrectedCommand>,
}

impl Iterator for CorrectedCommands {
    type Item = CorrectedCommand;

    fn next(&mut self) -> Option<CorrectedCommand> {
        loop {
            if let Some(corrected) = self.pending.pop_front() {
                return Some(corrected);
            }
            let rule = self.rules.next()?;
            if rule.is_match(&self.command) {
                self.pending.extend(rule.get_corrected_commands(&self.command));
            }
        }
    }
}

/// `organize_commands`: the first command, then the rest sorted by priority
/// without duplicates. The rest is computed only when requested.
pub struct OrganizedCommands<I: Iterator<Item = CorrectedCommand>> {
    source: Option<I>,
    first: Option<CorrectedCommand>,
    rest: VecDeque<CorrectedCommand>,
}

impl<I: Iterator<Item = CorrectedCommand>> Iterator for OrganizedCommands<I> {
    type Item = CorrectedCommand;

    fn next(&mut self) -> Option<CorrectedCommand> {
        if let Some(mut source) = self.source.take() {
            if self.first.is_none() {
                let first = source.next()?;
                self.first = Some(first.clone());
                self.source = Some(source);
                return Some(first);
            }
            let first = self.first.clone().expect("set above");
            let mut remaining: Vec<CorrectedCommand> = source.collect();
            remaining.sort_by_key(|c| c.priority);
            let mut without_duplicates: Vec<CorrectedCommand> = Vec::new();
            for command in remaining {
                if command != first && !without_duplicates.contains(&command) {
                    without_duplicates.push(command);
                }
            }
            without_duplicates.sort_by_key(|c| c.priority);
            logs::debug(&format!(
                "Corrected commands: {}",
                std::iter::once(&first)
                    .chain(&without_duplicates)
                    .map(|c| c.to_string())
                    .collect::<Vec<_>>()
                    .join(", ")
            ));
            self.rest = without_duplicates.into();
        }
        self.rest.pop_front()
    }
}

pub fn organize_commands<I: Iterator<Item = CorrectedCommand>>(corrected_commands: I) -> OrganizedCommands<I> {
    OrganizedCommands { source: Some(corrected_commands), first: None, rest: VecDeque::new() }
}

/// Returns sorted and unique corrected commands, computed lazily.
pub fn get_corrected_commands(command: &Command) -> OrganizedCommands<CorrectedCommands> {
    let rules = get_rules();
    organize_commands(CorrectedCommands {
        command: command.clone(),
        rules: rules.into_iter(),
        pending: VecDeque::new(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::pyvalue::PyValue;
    use crate::testing::*;
    use crate::types::SideEffect;
    use std::rc::Rc;

    fn names(rules: &[Rule]) -> Vec<String> {
        rules.iter().map(|r| r.name.clone()).collect()
    }

    #[test]
    fn test_get_loaded_rules() {
        let defs = [
            RuleDef { enabled_by_default: || false, ..RuleDef::new("bash", |_| true, |_| "".into()) },
            RuleDef::new("lisp", |_| true, |_| "".into()),
        ];
        settings().borrow_mut().set("rules", PyValue::List(vec![PyValue::AllEnabled]));
        assert_eq!(names(&get_loaded_rules(&defs)), vec!["lisp"]);
        settings().borrow_mut().set("rules", PyValue::List(vec![PyValue::AllEnabled, "bash".into()]));
        assert_eq!(names(&get_loaded_rules(&defs)), vec!["bash", "lisp"]);
        settings().borrow_mut().set("exclude_rules", vec!["lisp"]);
        assert_eq!(names(&get_loaded_rules(&defs)), vec!["bash"]);
    }

    #[test]
    fn rules_sorted_by_file_name_then_priority() {
        let mut defs = vec![
            RuleDef { priority: 900, ..RuleDef::new("b_rule", |_| true, |_| "".into()) },
            RuleDef::new("a_rule", |_| true, |_| "".into()),
            RuleDef { priority: 900, ..RuleDef::new("a.b", |_| true, |_| "".into()) },
        ];
        defs.sort_by_key(RuleDef::file_name);
        assert_eq!(defs.iter().map(|d| d.name).collect::<Vec<_>>(), vec!["a.b", "a_rule", "b_rule"]);
        let mut rules = get_loaded_rules(&defs);
        rules.sort_by_key(|rule| rule.priority);
        assert_eq!(names(&rules), vec!["a.b", "b_rule", "a_rule"]);
    }

    #[test]
    fn test_organize_commands() {
        let side_effect = SideEffect::new("x", |_, _| {});
        let commands = vec![
            CorrectedCommand::new("ls", None, 1000),
            CorrectedCommand::new("ls -la", None, 9000),
            CorrectedCommand::new("ls -lh", None, 100),
            CorrectedCommand::new("ls -lh", Some(side_effect.clone()), 100),
            CorrectedCommand::new("ls -la", None, 1000),
            CorrectedCommand::new("ls -lh", None, 9999),
        ];
        let organized: Vec<CorrectedCommand> = organize_commands(commands.into_iter()).collect();
        assert_eq!(
            organized,
            vec![
                CorrectedCommand::new("ls", None, 1000),
                CorrectedCommand::new("ls -lh", None, 100),
                CorrectedCommand::new("ls -lh", Some(side_effect), 100),
                CorrectedCommand::new("ls -la", None, 1000),
            ]
        );
        assert_eq!(organized.iter().map(|c| c.priority).collect::<Vec<_>>(), vec![1000, 100, 100, 1000]);
    }

    #[test]
    fn test_organize_commands_original() {
        let commands = vec![
            corrected("ls"),
            CorrectedCommand::new("ls -la", None, 9000),
            CorrectedCommand::new("ls -lh", None, 100),
            CorrectedCommand::new("echo café", None, 200),
            CorrectedCommand::new("ls -lh", None, 9999),
        ];
        let organized: Vec<CorrectedCommand> = organize_commands(commands.into_iter()).collect();
        assert_eq!(organized, vec![corrected("ls"), corrected("ls -lh"), corrected("echo café"), corrected("ls -la")]);
        assert_eq!(organized.iter().map(|c| c.priority).collect::<Vec<_>>(), vec![1000, 100, 200, 9000]);
    }

    #[test]
    fn organize_commands_is_lazy() {
        let produced = Rc::new(std::cell::Cell::new(0));
        let counter = produced.clone();
        let source = (0..3).map(move |n| {
            counter.set(counter.get() + 1);
            CorrectedCommand::new(format!("cmd{n}"), None, 1000)
        });
        let mut organized = organize_commands(source);
        assert_eq!(organized.next(), Some(corrected("cmd0")));
        assert_eq!(produced.get(), 1);
        assert_eq!(organized.collect::<Vec<_>>(), vec![corrected("cmd1"), corrected("cmd2")]);
        assert_eq!(produced.get(), 3);
    }

    #[test]
    fn corrected_commands_are_lazy_per_rule() {
        let calls = Rc::new(std::cell::RefCell::new(Vec::new()));
        let rules: Vec<Rule> = ["first", "second"]
            .iter()
            .map(|name| {
                let calls = calls.clone();
                let n = name.to_string();
                Rule {
                    get_new_command: Rc::new(move |_| {
                        calls.borrow_mut().push(n.clone());
                        n.clone().into()
                    }),
                    ..rule(name)
                }
            })
            .collect();
        let mut commands =
            CorrectedCommands { command: Command::new("x", ""), rules: rules.into_iter(), pending: VecDeque::new() };
        assert_eq!(commands.next(), Some(corrected("first")));
        assert_eq!(*calls.borrow(), vec!["first"]);
    }
}
