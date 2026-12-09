//! Port of `thefuck/rules/npm_wrong_command.py`.

use crate::prelude::*;
use crate::specific::npm::npm_available;

fn get_wrong_command(script_parts: &[String]) -> Option<String> {
    pystr::tail(script_parts, 1).iter().find(|part| !part.starts_with('-')).cloned()
}

fn match_(command: &Command) -> bool {
    sudo_support(command, |command| {
        for_app(command, &["npm"], |command| {
            pystr::at(command.script_parts(), 0) == "npm"
                && command.output().contains("where <command> is one of:")
                && get_wrong_command(command.script_parts()).is_some_and(|w| !w.is_empty())
        })
    })
}

fn get_available_commands(stdout: &str) -> Vec<String> {
    let mut commands_listing = false;
    let mut result = Vec::new();
    for line in stdout.split('\n') {
        if line.starts_with("where <command> is one of:") {
            commands_listing = true;
        } else if commands_listing {
            if line.is_empty() {
                break;
            }
            for command in line.split(", ") {
                let stripped = pystr::strip(command);
                if !stripped.is_empty() {
                    result.push(stripped.to_string());
                }
            }
        }
    }
    result
}

fn get_new_command(command: &Command) -> NewCommand {
    let npm_commands = get_available_commands(command.output());
    let wrong_command = get_wrong_command(command.script_parts())
        .unwrap_or_else(|| panic!("TypeError: object of type 'NoneType' has no len()"));
    let fixed = get_closest(&wrong_command, &npm_commands);
    replace_argument(&command.script, &wrong_command, &fixed).into()
}

pub const RULE: RuleDef =
    RuleDef { enabled_by_default: npm_available, ..RuleDef::new("npm_wrong_command", match_, get_new_command) };

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::*;

    const OUTPUT: &str = "
Usage: npm <command>

where <command> is one of:
    access, add-user, adduser, apihelp, author, bin, bugs, c,
    cache, completion, config, ddp, dedupe, deprecate, dist-tag,
    dist-tags, docs, edit, explore, faq, find, find-dupes, get,
    help, help-search, home, i, info, init, install, issues, la,
    link, list, ll, ln, login, logout, ls, outdated, owner,
    pack, ping, prefix, prune, publish, r, rb, rebuild, remove,
    repo, restart, rm, root, run-script, s, se, search, set,
    show, shrinkwrap, star, stars, start, stop, t, tag, team,
    test, tst, un, uninstall, unlink, unpublish, unstar, up,
    update, upgrade, v, verison, version, view, whoami

npm <cmd> -h     quick help on <cmd>
npm -l           display full usage info
npm faq          commonly asked questions
npm help <term>  search for help on <term>
npm help npm     involved overview

Specify configs in the ini-formatted file:
    /home/nvbn/.npmrc
or on the command line via: npm <command> --key value
Config info can be viewed via: npm help config

npm@2.14.7 /opt/node/lib/node_modules/npm
";

    #[test]
    fn test_match() {
        for script in ["npm urgrdae", "npm urgrade -g", "npm -f urgrade -g", "npm urg"] {
            assert!(match_(&cmd(script, OUTPUT)), "{script}");
        }
    }

    #[test]
    fn test_not_match() {
        for (script, output) in [("npm urgrade", ""), ("npm", OUTPUT), ("test urgrade", OUTPUT), ("npm -e", OUTPUT)] {
            assert!(!match_(&cmd(script, output)), "{script}");
        }
    }

    #[test]
    fn test_get_new_command() {
        for (script, result) in [
            ("npm urgrade", "npm upgrade"),
            ("npm -g isntall gulp", "npm -g install gulp"),
            ("npm isntall -g gulp", "npm install -g gulp"),
        ] {
            assert_eq!(get_new_command(&cmd(script, OUTPUT)), result, "{script}");
        }
    }
}
