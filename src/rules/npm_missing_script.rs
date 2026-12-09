//! Port of `thefuck/rules/npm_missing_script.py`.

use crate::prelude::*;
use crate::specific::npm::{get_scripts, npm_available};

fn match_(command: &Command) -> bool {
    for_app(command, &["npm"], |command| {
        command.script_parts().iter().any(|part| part.starts_with("ru"))
            && command.output().contains("npm ERR! missing script: ")
    })
}

fn get_new_command(command: &Command) -> NewCommand {
    let found = pyre::findall(r".*missing script: (.*)\n", command.output());
    let misspelled_script = pystr::at(&found, 0);
    replace_command(command, misspelled_script, &get_scripts()).into()
}

pub const RULE: RuleDef =
    RuleDef { enabled_by_default: npm_available, ..RuleDef::new("npm_missing_script", match_, get_new_command) };

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::*;

    fn output(script: &str) -> String {
        format!(
            "
npm ERR! Linux 4.4.0-31-generic
npm ERR! argv \"/opt/node/bin/node\" \"/opt/node/bin/npm\" \"run\" \"dvelop\"
npm ERR! node v4.4.7
npm ERR! npm  v2.15.8

npm ERR! missing script: {script}
npm ERR!
npm ERR! If you need help, you may report this error at:
npm ERR!     <https://github.com/npm/npm/issues>

npm ERR! Please include the following file with any support request:
npm ERR!     /home/nvbn/exp/code_view/client_web/npm-debug.log
"
        )
    }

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

    fn setup() {
        mock_run_stdout(RUN_SCRIPT_STDOUT);
    }

    #[test]
    fn test_match() {
        setup();
        for (script, out) in
            [("npm ru wach", "wach"), ("npm run live-tes", "live-tes"), ("npm run-script sahare", "sahare")]
        {
            assert!(match_(&cmd(script, &output(out))), "{script}");
        }
    }

    #[test]
    fn test_not_match() {
        setup();
        for command in [
            cmd("npm wach", &output("wach")),
            cmd("vim live-tes", &output("live-tes")),
            cmd("npm run-script sahare", ""),
        ] {
            assert!(!match_(&command), "{}", command.script);
        }
    }

    #[test]
    fn test_get_new_command() {
        for (script, out, result) in [
            ("npm ru wach-tests", "wach-tests", "npm ru watch-test"),
            ("npm -i run-script dvelop", "dvelop", "npm -i run-script develop"),
            ("npm -i run-script buld -X POST", "buld", "npm -i run-script build -X POST"),
        ] {
            setup();
            let new = get_new_command(&cmd(script, &output(out))).into_vec();
            assert_eq!(new[0], result, "{script}");
        }
    }
}
