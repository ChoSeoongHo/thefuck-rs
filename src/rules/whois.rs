//! Port of `thefuck/rules/whois.py`.

use crate::prelude::*;

const USES_PARAMS: [&str; 16] = [
    "", "ftp", "hdl", "prospero", "http", "imap", "https", "shttp", "rtsp", "rtsps", "rtspu", "sip", "sips", "mms",
    "sftp", "tel",
];

const SCHEME_CHARS: &str = "abcdefghijklmnopqrstuvwxyzABCDEFGHIJKLMNOPQRSTUVWXYZ0123456789+-.";

fn is_whatwg_c0_control_or_space(c: char) -> bool {
    c <= ' '
}

/// `_splitnetloc(url, 2)` for a url starting with `//`.
fn split_netloc(url: &str) -> (&str, &str) {
    let rest = &url[2..];
    let delim = rest.find(['/', '?', '#']).unwrap_or(rest.len());
    (&rest[..delim], &rest[delim..])
}

/// `_check_bracketed_host`
fn check_bracketed_host(hostname: &str) {
    if hostname.starts_with('v') {
        let valid = pyre::match_(r"\Av[a-fA-F0-9]+\..+\Z", hostname).is_some();
        if !valid {
            panic!("ValueError: IPvFuture address is invalid");
        }
    } else {
        let (addr, scope) = match hostname.split_once('%') {
            Some((addr, scope)) => (addr, Some(scope)),
            None => (hostname, None),
        };
        let invalid =
            || -> String { format!("ValueError: '{hostname}' does not appear to be an IPv4 or IPv6 address") };
        if addr.parse::<std::net::Ipv4Addr>().is_ok() && scope.is_none() {
            panic!("ValueError: An IPv4 address cannot be in brackets");
        }
        let scope_ok = scope.is_none_or(|s| !s.is_empty() && !s.contains('%'));
        if !scope_ok || addr.parse::<std::net::Ipv6Addr>().is_err() {
            panic!("{}", invalid());
        }
    }
}

/// `_check_bracketed_netloc`
fn check_bracketed_netloc(netloc: &str) {
    let hostname_and_port = netloc.rsplit('@').next().unwrap_or("");
    let (hostname, port) = match hostname_and_port.split_once('[') {
        Some((before_bracket, bracketed)) => {
            if !before_bracket.is_empty() {
                panic!("ValueError: Invalid IPv6 URL");
            }
            let (hostname, port) = bracketed.split_once(']').unwrap_or((bracketed, ""));
            if !port.is_empty() && !port.starts_with(':') {
                panic!("ValueError: Invalid IPv6 URL");
            }
            (hostname, port)
        }
        None => {
            let (hostname, port) = hostname_and_port.split_once(':').unwrap_or((hostname_and_port, ""));
            (hostname, port)
        }
    };
    let _ = port;
    check_bracketed_host(hostname);
}

/// `(urlparse(url).netloc, urlparse(url).path)` with Python 3.11 semantics
/// (no NFKC netloc validation for non-ASCII hosts).
fn urlparse_netloc_path(url: &str) -> (String, String) {
    let mut url: String = url.trim_start_matches(is_whatwg_c0_control_or_space).to_string();
    url.retain(|c| !matches!(c, '\t' | '\r' | '\n'));
    let mut scheme = String::new();
    let mut netloc = String::new();

    if let Some(i) = url.find(':') {
        let first = url.chars().next();
        if i > 0 && first.is_some_and(|c| c.is_ascii_alphabetic()) && url[..i].chars().all(|c| SCHEME_CHARS.contains(c))
        {
            scheme = url[..i].to_lowercase();
            url = url[i + 1..].to_string();
        }
    }
    if url.starts_with("//") {
        let (n, rest) = split_netloc(&url);
        netloc = n.to_string();
        url = rest.to_string();
        if (netloc.contains('[') && !netloc.contains(']')) || (netloc.contains(']') && !netloc.contains('[')) {
            panic!("ValueError: Invalid IPv6 URL");
        }
        if netloc.contains('[') && netloc.contains(']') {
            check_bracketed_netloc(&netloc);
        }
    }
    if let Some((before, _)) = url.split_once('#') {
        url = before.to_string();
    }
    if let Some((before, _)) = url.split_once('?') {
        url = before.to_string();
    }
    if USES_PARAMS.contains(&scheme.as_str()) && url.contains(';') {
        let i = if url.contains('/') {
            let start = url.rfind('/').unwrap_or(0);
            url[start..].find(';').map(|i| i + start)
        } else {
            url.find(';')
        };
        if let Some(i) = i {
            url.truncate(i);
        }
    }
    (netloc, url)
}

fn match_(command: &Command) -> bool {
    // Any `whois` command with at least one argument is a candidate:
    //   - if there is a slash: keep only the FQDN;
    //   - if there is no slash but there is a point: remove the left-most subdomain.
    // We can't remove all subdomains because we can't know which part is the domain.
    for_app_at_least(command, &["whois"], 1, |_| true)
}

fn get_new_command(command: &Command) -> NewCommand {
    let url = pystr::at(command.script_parts(), 1);

    if command.script.contains('/') {
        format!("whois {}", urlparse_netloc_path(url).0).into()
    } else if command.script.contains('.') {
        let (_, path) = urlparse_netloc_path(url);
        let path: Vec<&str> = path.split('.').collect();
        (1..path.len()).map(|n| format!("whois {}", path[n..].join("."))).collect::<Vec<_>>().into()
    } else {
        NewCommand::PyNone
    }
}

pub const RULE: RuleDef = RuleDef::new("whois", match_, get_new_command);

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::*;

    #[test]
    fn test_match() {
        for script in [
            "whois https://en.wikipedia.org/wiki/Main_Page",
            "whois https://en.wikipedia.org/",
            "whois meta.unix.stackexchange.com",
        ] {
            assert!(match_(&cmd(script, "")), "{script}");
        }
    }

    #[test]
    fn test_not_match() {
        assert!(!match_(&cmd("whois", "")));
    }

    #[test]
    fn test_get_new_command() {
        assert_eq!(
            get_new_command(&cmd("whois https://en.wikipedia.org/wiki/Main_Page", "")),
            "whois en.wikipedia.org"
        );
        assert_eq!(get_new_command(&cmd("whois https://en.wikipedia.org/", "")), "whois en.wikipedia.org");
        assert_eq!(
            get_new_command(&cmd("whois meta.unix.stackexchange.com", "")),
            vec!["whois unix.stackexchange.com", "whois stackexchange.com", "whois com"]
        );
    }

    #[test]
    #[should_panic(expected = "ValueError: An IPv4 address cannot be in brackets")]
    fn urlparse_bracketed_ipv4() {
        urlparse_netloc_path("http://[1.2.3.4]/");
    }

    #[test]
    #[should_panic(expected = "ValueError: 'zz' does not appear to be an IPv4 or IPv6 address")]
    fn urlparse_bracketed_garbage() {
        urlparse_netloc_path("http://[zz]/");
    }

    #[test]
    #[should_panic(expected = "ValueError: Invalid IPv6 URL")]
    fn urlparse_unbalanced_bracket() {
        urlparse_netloc_path("http://[::1/");
    }

    #[test]
    fn urlparse_extra_cases() {
        for (url, netloc, path) in [
            ("https://user@host:80/a;b/c;d?q#f", "user@host:80", "/a;b/c"),
            ("//host/path", "host", "/path"),
            ("example.com:80", "", "80"),
            ("HTTP://Example.COM/x", "Example.COM", "/x"),
            ("host.com/a.b;c.d", "", "host.com/a.b"),
            ("a.b;c.d", "", "a.b"),
            ("  \thttp://x.y/z", "x.y", "/z"),
            ("http://[::1]:80/x", "[::1]:80", "/x"),
            ("foo://h/p;q", "h", "/p;q"),
            ("1http://x/y", "", "1http://x/y"),
            ("a\tb.c/d", "", "ab.c/d"),
            ("http://[v1.x]/p", "[v1.x]", "/p"),
            ("ht tp://x/y", "", "ht tp://x/y"),
            ("x.y.z;p.q/r", "", "x.y.z;p.q/r"),
        ] {
            assert_eq!(urlparse_netloc_path(url), (netloc.to_string(), path.to_string()), "{url}");
        }
    }

    #[test]
    fn get_new_command_returns_none_for_a_bare_name() {
        assert_eq!(get_new_command(&cmd("whois foo", "")), NewCommand::PyNone);
    }
}
