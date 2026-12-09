//! `os.path` semantics (`posixpath` on Unix, `ntpath` on Windows).

#[cfg(windows)]
pub const SEP: &str = "\\";
#[cfg(not(windows))]
pub const SEP: &str = "/";

#[cfg(windows)]
pub const PATHSEP: &str = ";";
#[cfg(not(windows))]
pub const PATHSEP: &str = ":";

pub mod posix {
    pub fn join(base: &str, parts: &[&str]) -> String {
        let mut path = base.to_string();
        for b in parts {
            if b.starts_with('/') {
                path = b.to_string();
            } else if path.is_empty() || path.ends_with('/') {
                path.push_str(b);
            } else {
                path.push('/');
                path.push_str(b);
            }
        }
        path
    }

    pub fn split(p: &str) -> (String, String) {
        let i = p.rfind('/').map_or(0, |i| i + 1);
        let (head, tail) = (&p[..i], &p[i..]);
        let head = if !head.is_empty() && head.chars().any(|c| c != '/') { head.trim_end_matches('/') } else { head };
        (head.to_string(), tail.to_string())
    }

    pub fn basename(p: &str) -> String {
        p[p.rfind('/').map_or(0, |i| i + 1)..].to_string()
    }

    pub fn dirname(p: &str) -> String {
        split(p).0
    }

    pub fn isabs(p: &str) -> bool {
        p.starts_with('/')
    }

    pub fn splitext(p: &str) -> (String, String) {
        super::splitext_generic(p, &['/'])
    }

    pub fn normpath(path: &str) -> String {
        if path.is_empty() {
            return ".".into();
        }
        let mut initial = if path.starts_with('/') { 1 } else { 0 };
        if initial == 1 && path.starts_with("//") && !path.starts_with("///") {
            initial = 2;
        }
        let mut comps: Vec<&str> = Vec::new();
        for comp in path.split('/') {
            if comp.is_empty() || comp == "." {
                continue;
            }
            if comp != ".." || (initial == 0 && comps.is_empty()) || comps.last() == Some(&"..") {
                comps.push(comp);
            } else if !comps.is_empty() {
                comps.pop();
            }
        }
        let joined = format!("{}{}", "/".repeat(initial), comps.join("/"));
        if joined.is_empty() { ".".into() } else { joined }
    }
}

pub mod nt {
    fn is_sep(c: char) -> bool {
        c == '\\' || c == '/'
    }

    pub fn splitdrive(p: &str) -> (String, String) {
        let chars: Vec<char> = p.chars().collect();
        if chars.len() >= 2 {
            let norm: String = p.replace('/', "\\");
            let nchars: Vec<char> = norm.chars().collect();
            if nchars[0] == '\\' && nchars[1] == '\\' && nchars.get(2) != Some(&'\\') {
                let index = nchars.iter().skip(2).position(|&c| c == '\\').map(|i| i + 2);
                let Some(index) = index else { return (String::new(), p.into()) };
                let index2 = nchars.iter().skip(index + 1).position(|&c| c == '\\').map(|i| i + index + 1);
                if index2 == Some(index + 1) {
                    return (String::new(), p.into());
                }
                let index2 = index2.unwrap_or(chars.len());
                return (chars[..index2].iter().collect(), chars[index2..].iter().collect());
            }
            if nchars[1] == ':' {
                return (chars[..2].iter().collect(), chars[2..].iter().collect());
            }
        }
        (String::new(), p.into())
    }

    pub fn join(base: &str, parts: &[&str]) -> String {
        let (mut drive, mut path) = splitdrive(base);
        for p in parts {
            let (p_drive, p_path) = splitdrive(p);
            if p_path.starts_with(is_sep) {
                if !p_drive.is_empty() || drive.is_empty() {
                    drive = p_drive;
                }
                path = p_path;
                continue;
            } else if !p_drive.is_empty() && p_drive != drive {
                if p_drive.to_lowercase() != drive.to_lowercase() {
                    drive = p_drive;
                    path = p_path;
                    continue;
                }
                drive = p_drive;
            }
            if !path.is_empty() && !path.ends_with(is_sep) {
                path.push('\\');
            }
            path.push_str(&p_path);
        }
        if !path.is_empty() && !path.starts_with(is_sep) && !drive.is_empty() && !drive.ends_with(':') {
            return format!("{drive}\\{path}");
        }
        format!("{drive}{path}")
    }

    pub fn split(p: &str) -> (String, String) {
        let (d, rest) = splitdrive(p);
        let chars: Vec<char> = rest.chars().collect();
        let mut i = chars.len();
        while i > 0 && !is_sep(chars[i - 1]) {
            i -= 1;
        }
        let head: String = chars[..i].iter().collect();
        let tail: String = chars[i..].iter().collect();
        let stripped = head.trim_end_matches(is_sep);
        let head = if stripped.is_empty() { head.clone() } else { stripped.to_string() };
        (format!("{d}{head}"), tail)
    }

    pub fn basename(p: &str) -> String {
        split(p).1
    }

    pub fn dirname(p: &str) -> String {
        split(p).0
    }

    pub fn isabs(p: &str) -> bool {
        let s: String = p.chars().take(3).collect::<String>().replace('/', "\\");
        s.starts_with('\\') || s.chars().skip(1).collect::<String>().starts_with(":\\")
    }

    pub fn splitext(p: &str) -> (String, String) {
        super::splitext_generic(p, &['\\', '/'])
    }

    pub fn normpath(path: &str) -> String {
        let path = path.replace('/', "\\");
        let (mut prefix, mut rest) = splitdrive(&path);
        if rest.starts_with('\\') {
            prefix.push('\\');
            rest = rest.trim_start_matches('\\').to_string();
        }
        let mut comps: Vec<&str> = Vec::new();
        for comp in rest.split('\\') {
            if comp.is_empty() || comp == "." {
                continue;
            }
            if comp == ".." {
                if comps.last().is_some_and(|c| *c != "..") {
                    comps.pop();
                } else if comps.is_empty() && prefix.ends_with('\\') {
                    continue;
                } else {
                    comps.push(comp);
                }
            } else {
                comps.push(comp);
            }
        }
        let joined = format!("{}{}", prefix, comps.join("\\"));
        if joined.is_empty() { ".".into() } else { joined }
    }
}

fn splitext_generic(p: &str, seps: &[char]) -> (String, String) {
    let sep_index = p.rfind(|c| seps.contains(&c));
    let dot_index = p.rfind('.');
    if let Some(dot) = dot_index
        && sep_index.is_none_or(|s| dot > s)
    {
        let filename_start = sep_index.map_or(0, |s| s + 1);
        if p[filename_start..dot].chars().any(|c| c != '.') {
            return (p[..dot].to_string(), p[dot..].to_string());
        }
    }
    (p.to_string(), String::new())
}

#[cfg(windows)]
pub use nt as native;
#[cfg(not(windows))]
pub use posix as native;

pub fn join(base: &str, parts: &[&str]) -> String {
    native::join(base, parts)
}

pub fn split(p: &str) -> (String, String) {
    native::split(p)
}

pub fn basename(p: &str) -> String {
    native::basename(p)
}

pub fn dirname(p: &str) -> String {
    native::dirname(p)
}

pub fn isabs(p: &str) -> bool {
    native::isabs(p)
}

pub fn splitext(p: &str) -> (String, String) {
    native::splitext(p)
}

pub fn normpath(p: &str) -> String {
    native::normpath(p)
}

/// `os.path.abspath(p)` against the (hookable) current directory.
pub fn abspath(p: &str) -> String {
    if isabs(p) { normpath(p) } else { normpath(&join(&crate::os::getcwd(), &[p])) }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn posix_paths() {
        assert_eq!(posix::join("/a", &["b", "c"]), "/a/b/c");
        assert_eq!(posix::join("/a/", &["/b"]), "/b");
        assert_eq!(posix::split("/a/b/"), ("/a/b".into(), "".into()));
        assert_eq!(posix::split("/"), ("/".into(), "".into()));
        assert_eq!(posix::basename("/usr/bin/git"), "git");
        assert_eq!(posix::splitext("a/.bashrc"), ("a/.bashrc".into(), "".into()));
        assert_eq!(posix::splitext("a/b.tar.gz"), ("a/b.tar".into(), ".gz".into()));
        assert_eq!(posix::normpath("/a/./b/../c//"), "/a/c");
        assert_eq!(posix::normpath("../a/.."), "..");
        assert_eq!(posix::normpath("//a"), "//a");
    }

    #[test]
    fn nt_paths() {
        assert_eq!(nt::join("C:\\a", &["b"]), "C:\\a\\b");
        assert_eq!(nt::join("C:", &["b"]), "C:b");
        assert_eq!(nt::split("C:\\a\\b"), ("C:\\a".into(), "b".into()));
        assert_eq!(nt::basename("C:/x/git.exe"), "git.exe");
        assert!(nt::isabs("C:\\x"));
        assert!(nt::isabs("/x"));
        assert!(!nt::isabs("x"));
        assert_eq!(nt::normpath("C:/a/../b/./c"), "C:\\b\\c");
    }
}
