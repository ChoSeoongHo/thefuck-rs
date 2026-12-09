//! Port of `thefuck/rules/git_clone_missing.py`.

use crate::prelude::*;

/// `(scheme, netloc)` of `urllib.parse.urlparse(url, scheme=default_scheme)`.
fn urlparse(url: &str, default_scheme: &str) -> (String, String) {
    let is_control_or_space = |c: char| c <= ' ';
    let url: String = url.trim_start_matches(is_control_or_space).replace(['\t', '\r', '\n'], "");
    let mut scheme = default_scheme.trim_matches(is_control_or_space).replace(['\t', '\r', '\n'], "");
    let mut rest = url.as_str();
    if let Some(i) = rest.find(':') {
        let head = &rest[..i];
        let first = head.chars().next();
        if i > 0
            && first.is_some_and(|c| c.is_ascii_alphabetic())
            && head.chars().all(|c| c.is_ascii_alphanumeric() || "+-.".contains(c))
        {
            scheme = head.to_lowercase();
            rest = &rest[i + 1..];
        }
    }
    let mut netloc = "";
    if let Some(after) = rest.strip_prefix("//") {
        let end = after.find(['/', '?', '#']).unwrap_or(after.len());
        netloc = &after[..end];
        if (netloc.contains('[') && !netloc.contains(']')) || (netloc.contains(']') && !netloc.contains('[')) {
            panic!("ValueError: Invalid IPv6 URL");
        }
        if let (Some((_, after_bracket)), true) = (netloc.split_once('['), netloc.contains(']')) {
            let host = after_bracket.split_once(']').map_or(after_bracket, |(h, _)| h);
            let is_future_ip = host.starts_with('v') && pyre::fullmatch(r"v[a-fA-F0-9]+\..+", host).is_some();
            if !is_future_ip && host.parse::<std::net::Ipv6Addr>().is_err() {
                panic!("ValueError: '{host}' does not appear to be an IPv4 or IPv6 address");
            }
        }
    }
    (scheme, netloc.to_string())
}

fn match_(command: &Command) -> bool {
    // We want it to be a URL by itself
    if command.script_parts().len() != 1 {
        return false;
    }
    // Ensure we got the error we expected
    if which(&command.script_parts()[0]).is_some_and(|p| !p.is_empty())
        || !(command.output().contains("No such file or directory")
            || command.output().contains("not found")
            || command.output().contains("is not recognised as"))
    {
        return false;
    }
    let (scheme, netloc) = urlparse(&command.script, "ssh");
    // HTTP URLs need a network address
    if netloc.is_empty() && scheme != "ssh" {
        return false;
    }
    // SSH needs a username and a splitter between the path
    if scheme == "ssh" && !(command.script.contains('@') && command.script.contains(':')) {
        return false;
    }
    ["http", "https", "ssh"].contains(&scheme.as_str())
}

fn get_new_command(command: &Command) -> NewCommand {
    format!("git clone {}", command.script).into()
}

pub const RULE: RuleDef = RuleDef::new("git_clone_missing", match_, get_new_command);

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::*;

    const VALID_URLS: [&str; 6] = [
        "https://github.com/nvbn/thefuck.git",
        "https://github.com/nvbn/thefuck",
        "http://github.com/nvbn/thefuck.git",
        "git@github.com:nvbn/thefuck.git",
        "git@github.com:nvbn/thefuck",
        "ssh://git@github.com:nvbn/thefuck.git",
    ];
    const INVALID_URLS: [&str; 9] = [
        "",
        "notacommand",
        "ssh git@github.com:nvbn/thefrick.git",
        "git clone foo",
        "git clone https://github.com/nvbn/thefuck.git",
        "github.com/nvbn/thefuck.git",
        "github.com:nvbn/thefuck.git",
        "git clone git clone ssh://git@github.com:nvbn/thefrick.git",
        "https:/github.com/nvbn/thefuck.git",
    ];
    const OUTPUTS: [&str; 3] = ["No such file or directory", "not found", "is not recognised as"];

    #[test]
    fn test_match() {
        for url in VALID_URLS {
            for output in OUTPUTS {
                assert!(match_(&cmd(url, output)), "{url} {output}");
            }
        }
    }

    #[test]
    fn test_not_match() {
        for url in INVALID_URLS {
            for output in OUTPUTS.iter().chain(&["some other output"]) {
                assert!(!match_(&cmd(url, output)), "{url} {output}");
            }
        }
    }

    #[test]
    fn test_urlparse_matches_python() {
        for (url, scheme, netloc) in [
            ("https://github.com/a", "https", "github.com"),
            ("git@github.com:a/b", "ssh", ""),
            ("ssh://git@h:a.git", "ssh", "git@h:a.git"),
            ("https:/x.com", "https", ""),
            ("github.com:a/b.git", "github.com", ""),
            ("  http://x", "http", "x"),
            ("ftp://", "ftp", ""),
            ("HTTP://X.COM", "http", "X.COM"),
            ("1abc://x", "ssh", ""),
            ("a_b://x", "ssh", ""),
            ("http://[::1]/x", "http", "[::1]"),
            ("git@[x]:a", "ssh", ""),
        ] {
            assert_eq!(urlparse(url, "ssh"), (scheme.to_string(), netloc.to_string()), "{url}");
        }
    }

    #[test]
    #[should_panic(expected = "Invalid IPv6 URL")]
    fn test_urlparse_unbalanced_bracket() {
        urlparse("http://[x", "ssh");
    }

    #[test]
    #[should_panic(expected = "does not appear to be an IPv4 or IPv6 address")]
    fn test_urlparse_bad_bracketed_host() {
        urlparse("http://[abc]/", "ssh");
    }

    #[test]
    fn test_get_new_command() {
        for url in VALID_URLS {
            for output in OUTPUTS {
                assert_eq!(get_new_command(&cmd(url, output)), format!("git clone {url}"));
            }
        }
    }
}
