use crate::conf::settings;
use crate::logs;
use crate::os;
use crate::pyvalue::str_repr;

/// Python `repr` of an environment dict.
fn dict_repr(env: &[(String, String)]) -> String {
    let items: Vec<String> = env.iter().map(|(k, v)| format!("{}: {}", str_repr(k), str_repr(v))).collect();
    format!("{{{}}}", items.join(", "))
}

/// Runs the script and obtains its stdout and stderr.
pub fn get_output(script: &str, expanded: &str) -> Option<String> {
    let mut env = os::environ();
    for (key, value) in settings().borrow().env() {
        match env.iter_mut().find(|(k, _)| *k == key) {
            Some(entry) => entry.1 = value,
            None => env.push((key, value)),
        }
    }
    let split_expand = crate::shlex::split(expanded).unwrap_or_else(|e| panic!("ValueError: {e}"));
    let is_slow = match split_expand.first() {
        Some(first) => settings().borrow().slow_commands().contains(first),
        None => false,
    };
    let _timer = logs::debug_time(format!(
        "Call: {}; with env: {}; is slow: {}",
        script,
        dict_repr(&env),
        if is_slow { "True" } else { "False" }
    ));
    let timeout = {
        let s = settings();
        let s = s.borrow();
        if is_slow { s.wait_slow_command() } else { s.wait_command() }
    };
    let result = os::run_shell_with_timeout(expanded, &env, timeout).unwrap_or_else(|e| panic!("OSError: {e}"));
    match result {
        Some(bytes) => {
            let output = String::from_utf8_lossy(&bytes).into_owned();
            logs::debug(&format!("Received output: {output}"));
            Some(output)
        }
        None => {
            logs::debug("Execution timed out!");
            None
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::RefCell;
    use std::rc::Rc;

    type Calls = Rc<RefCell<Vec<(String, Vec<(String, String)>, f64)>>>;

    fn mock_timeout_run(result: Option<&'static [u8]>) -> Calls {
        let calls = Rc::new(RefCell::new(Vec::new()));
        let seen = calls.clone();
        os::with_hooks(|h| {
            h.run_timeout = Some(Rc::new(move |cmd: &str, env: &[(String, String)], timeout| {
                seen.borrow_mut().push((cmd.to_string(), env.to_vec(), timeout));
                Ok(result.map(<[u8]>::to_vec))
            }))
        });
        calls
    }

    #[test]
    fn test_get_output() {
        let calls = mock_timeout_run(Some(b"output"));
        assert_eq!(get_output("ls", "ls"), Some("output".to_string()));
        let (cmd, env, timeout) = calls.borrow()[0].clone();
        assert_eq!(cmd, "ls");
        assert_eq!(timeout, 3.0);
        let mut expected = os::environ();
        expected.extend([("LC_ALL".into(), "C".into()), ("LANG".into(), "C".into()), ("GIT_TRACE".into(), "1".into())]);
        assert_eq!(env, expected);
    }

    #[test]
    fn test_get_output_invalid_continuation_byte() {
        mock_timeout_run(Some(b"ls: illegal option -- \xc3\nusage: ls [-@ABC...] [file ...]\n"));
        assert_eq!(
            get_output("ls -f", "ls -f"),
            Some("ls: illegal option -- \u{fffd}\nusage: ls [-@ABC...] [file ...]\n".to_string())
        );
    }

    #[test]
    fn test_wait_output_is_slow() {
        settings().borrow_mut().set("slow_commands", vec!["lein"]);
        let calls = mock_timeout_run(None);
        assert_eq!(get_output("lein repl", "lein repl"), None);
        assert_eq!(calls.borrow()[0].2, 15.0);
    }

    #[test]
    fn unbalanced_quotes_raise() {
        mock_timeout_run(Some(b""));
        let err = crate::exc::catch(|| get_output("echo \"a", "echo \"a")).unwrap_err();
        assert_eq!(err.message, "ValueError: No closing quotation");
    }

    #[test]
    fn debug_line_uses_python_dict_repr() {
        assert_eq!(dict_repr(&[("A".into(), "it's".into())]), "{'A': \"it's\"}");
    }

    #[cfg(unix)]
    #[test]
    fn real_process_output_and_timeout() {
        crate::testing::set_env("PATH", "/usr/bin:/bin");
        assert_eq!(
            os::run_shell_with_timeout("echo out; echo err >&2", &os::environ(), 3.0).unwrap(),
            Some(b"out\nerr\n".to_vec())
        );
        assert_eq!(os::run_shell_with_timeout("sleep 5", &os::environ(), 0.2).unwrap(), None);
        assert_eq!(os::run_shell_with_timeout("read x; echo got", &os::environ(), 0.3).unwrap(), None);
    }
}
