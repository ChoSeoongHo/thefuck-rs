//! Port of `thefuck/rules/port_already_in_use.py`.

use crate::prelude::*;

fn enabled_by_default() -> bool {
    which("lsof").is_some()
}

const PATTERNS: [&str; 4] = [
    r"bind on address \('.*', (?P<port>\d+)\)",
    r"Unable to bind [^ ]*:(?P<port>\d+)",
    r"can't listen on port (?P<port>\d+)",
    r"listen EADDRINUSE [^ ]*:(?P<port>\d+)",
];

fn get_pid_by_port(port: &str) -> Option<String> {
    memoize("rules.port_already_in_use._get_pid_by_port", port, || {
        let out = os::run(&os::ProcSpec::new(&["lsof", "-i", &format!(":{port}")])).unwrap_or_else(|e| os::raise(e));
        let text = out.stdout_str();
        let lines: Vec<&str> = text.split('\n').collect();
        if lines.len() > 1 {
            let fields = pystr::split_ws(lines[1]);
            Some(pystr::at(&fields, 1).to_string())
        } else {
            None
        }
    })
}

fn get_used_port(command: &Command) -> Option<String> {
    memoize("rules.port_already_in_use._get_used_port", &format!("{command:?}"), || {
        for pattern in PATTERNS {
            if let Some(matched) = pyre::search(pattern, command.output()) {
                return matched.name("port").map(str::to_string);
            }
        }
        None
    })
}

fn match_(command: &Command) -> bool {
    match get_used_port(command) {
        Some(port) if !port.is_empty() => get_pid_by_port(&port).is_some_and(|pid| !pid.is_empty()),
        _ => false,
    }
}

fn get_new_command(command: &Command) -> NewCommand {
    let port = get_used_port(command);
    let pid = port.as_deref().map_or_else(|| get_pid_by_port("None"), get_pid_by_port);
    let pid = pid.unwrap_or_else(|| "None".to_string());
    shell().and_(&[&format!("kill {pid}"), &command.script]).into()
}

pub const RULE: RuleDef =
    RuleDef { enabled_by_default, ..RuleDef::new("port_already_in_use", match_, get_new_command) };

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::*;

    fn outputs() -> Vec<&'static str> {
        vec![
            "

DE 70% 1/1 build modulesevents.js:141
      throw er; // Unhandled 'error' event
      ^

Error: listen EADDRINUSE 127.0.0.1:8080
    at Object.exports._errnoException (util.js:873:11)
    at exports._exceptionWithHostPort (util.js:896:20)
    at Server._listen2 (net.js:1250:14)
    at listen (net.js:1286:10)
    at net.js:1395:9
    at GetAddrInfoReqWrap.asyncCallback [as callback] (dns.js:64:16)
    at GetAddrInfoReqWrap.onlookup [as oncomplete] (dns.js:83:10)

    ",
            "
[6:40:01 AM] <START> Building Dependency Graph
[6:40:01 AM] <START> Crawling File System
 ERROR  Packager can't listen on port 8080
Most likely another process is already using this port
Run the following command to find out which process:

   lsof -n -i4TCP:8080

You can either shut down the other process:

   kill -9 <PID>

or run packager on different port.

    ",
            r#"
Traceback (most recent call last):
  File "/usr/lib/python3.5/runpy.py", line 184, in _run_module_as_main
    "__main__", mod_spec)
  File "/usr/lib/python3.5/runpy.py", line 85, in _run_code
    exec(code, run_globals)
  File "/home/nvbn/exp/code_view/server/code_view/main.py", line 14, in <module>
    web.run_app(app)
  File "/home/nvbn/.virtualenvs/code_view/lib/python3.5/site-packages/aiohttp/web.py", line 310, in run_app
    backlog=backlog))
  File "/usr/lib/python3.5/asyncio/base_events.py", line 373, in run_until_complete
    return future.result()
  File "/usr/lib/python3.5/asyncio/futures.py", line 274, in result
    raise self._exception
  File "/usr/lib/python3.5/asyncio/tasks.py", line 240, in _step
    result = coro.send(None)
  File "/usr/lib/python3.5/asyncio/base_events.py", line 953, in create_server
    % (sa, err.strerror.lower()))
OSError: [Errno 98] error while attempting to bind on address ('0.0.0.0', 8080): address already in use
Task was destroyed but it is pending!
task: <Task pending coro=<RedisProtocol._reader_coroutine() running at /home/nvbn/.virtualenvs/code_view/lib/python3.5/site-packages/asyncio_redis/protocol.py:921> wait_for=<Future pending cb=[Task._wakeup()]>>
    "#,
        ]
    }

    const LSOF_STDOUT: &str = "COMMAND   PID USER   FD   TYPE DEVICE SIZE/OFF NODE NAME
node    18233 nvbn   16u  IPv4 557134      0t0  TCP localhost:http-alt (LISTEN)
";

    #[test]
    fn test_match() {
        crate::utils::set_memoize_disabled(true);
        mock_run_stdout(LSOF_STDOUT);
        for output in outputs().into_iter().chain(outputs()) {
            assert!(match_(&cmd("./app", output)), "{output}");
        }
    }

    #[test]
    fn test_not_match() {
        crate::utils::set_memoize_disabled(true);
        for (command, lsof_output) in
            [(cmd("./app", ""), LSOF_STDOUT), (cmd("./app", outputs()[1]), ""), (cmd("./app", outputs()[2]), "")]
        {
            mock_run_stdout(lsof_output);
            assert!(!match_(&command), "{}", command.output());
        }
    }

    #[test]
    fn test_get_new_command() {
        mock_run_stdout(LSOF_STDOUT);
        for output in outputs().into_iter().chain(outputs()) {
            assert_eq!(get_new_command(&cmd("./app", output)), "kill 18233 && ./app", "{output}");
        }
    }

    #[test]
    fn enabled_with_lsof() {
        mock_which(|name| (name == "lsof").then(|| "/usr/bin/lsof".to_string()));
        assert!((RULE.enabled_by_default)());
        mock_which(|_| None);
        assert!(!(RULE.enabled_by_default)());
    }
}
