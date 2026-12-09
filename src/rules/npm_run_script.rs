//! Port of `thefuck/rules/npm_run_script.py`.

use crate::prelude::*;
use crate::specific::npm::{get_scripts, npm_available};

fn match_(command: &Command) -> bool {
    for_app(command, &["npm"], |command| {
        command.output().contains("Usage: npm <command>")
            && !command.script_parts().iter().any(|part| part.starts_with("ru"))
            && {
                // `parts[1] in get_scripts()` indexes before running npm.
                let part = pystr::at(command.script_parts(), 1);
                get_scripts().contains(part)
            }
    })
}

fn get_new_command(command: &Command) -> NewCommand {
    let mut parts = command.script_parts().to_vec();
    parts.insert(1.min(parts.len()), "run-script".to_string());
    parts.join(" ").into()
}

pub const RULE: RuleDef =
    RuleDef { enabled_by_default: npm_available, ..RuleDef::new("npm_run_script", match_, get_new_command) };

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
    update, upgrade, v, version, view, whoami

npm <cmd> -h     quick help on <cmd>
npm -l           display full usage info
npm faq          commonly asked questions
npm help <term>  search for help on <term>
npm help npm     involved overview

Specify configs in the ini-formatted file:
    /home/nvbn/.npmrc
or on the command line via: npm <command> --key value
Config info can be viewed via: npm help config

";

    const RUN_SCRIPT_STDOUT: &str = "
Lifecycle scripts included in code-view-web:
  test
    jest

available via `npm run-script`:
  build
    cp node_modules/ace-builds/src-min/ -a resources/ace/ && webpack --progress --colors -p --config ./webpack.production.config.js
  develop
    cp node_modules/ace-builds/src/ -a resources/ace/ && webpack-dev-server --progress --colors
  watch-test
    jest --verbose --watch

";

    fn setup(stdout: &str) {
        crate::utils::set_memoize_disabled(true);
        mock_run_stdout(stdout);
    }

    #[test]
    fn test_match() {
        for script in ["npm watch-test", "npm develop"] {
            setup(RUN_SCRIPT_STDOUT);
            assert!(match_(&cmd(script, OUTPUT)), "{script}");
        }
    }

    #[test]
    fn test_not_match() {
        for command in [
            cmd("npm test", "TEST FAIL"),
            cmd("npm watch-test", "TEST FAIL"),
            cmd("npm test", OUTPUT),
            cmd("vim watch-test", OUTPUT),
        ] {
            setup(RUN_SCRIPT_STDOUT);
            assert!(!match_(&command), "{}", command.script);
        }
    }

    #[test]
    fn test_get_new_command() {
        for (script, result) in [
            ("npm watch-test", "npm run-script watch-test"),
            ("npm -i develop", "npm run-script -i develop"),
            ("npm -i watch-script --path ..", "npm run-script -i watch-script --path .."),
        ] {
            setup(RUN_SCRIPT_STDOUT);
            assert_eq!(get_new_command(&cmd(script, OUTPUT)), result, "{script}");
        }
    }
}
