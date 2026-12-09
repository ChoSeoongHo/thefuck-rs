use crate::os;
use crate::pyre;
use crate::pystr;
use crate::utils::{memoize, which};

/// `thefuck.specific.npm.npm_available`
pub fn npm_available() -> bool {
    which("npm").is_some()
}

/// `get_scripts()`: custom npm scripts from `npm run-script`.
pub fn get_scripts() -> Vec<String> {
    memoize("specific.npm.get_scripts", "", || {
        let out = os::run(&os::ProcSpec::new(&["npm", "run-script"])).unwrap_or_else(|e| os::raise(e));
        let mut should_yield = false;
        let mut scripts = Vec::new();
        for line in out.stdout_lines() {
            if line.contains("available via `npm run-script`:") {
                should_yield = true;
                continue;
            }
            if should_yield && pyre::match_(r"^  [^ ]+", &line).is_some() {
                scripts.push(pystr::strip(&line).split(' ').next().unwrap_or("").to_string());
            }
        }
        scripts
    })
}

#[cfg(test)]
mod tests {
    use super::*;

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

    #[test]
    fn test_get_scripts() {
        crate::utils::set_memoize_disabled(true);
        crate::testing::mock_run(|spec| {
            assert_eq!(spec.args, vec!["npm", "run-script"]);
            Ok(os::ProcOutput::with_stdout(RUN_SCRIPT_STDOUT))
        });
        assert_eq!(get_scripts(), vec!["build", "develop", "watch-test"]);
    }
}
