//! Port of `thefuck/rules/dirty_untar.py`.

use crate::prelude::*;
use crate::pypath;

const TAR_EXTENSIONS: [&str; 15] = [
    ".tar",
    ".tar.Z",
    ".tar.bz2",
    ".tar.gz",
    ".tar.lz",
    ".tar.lzma",
    ".tar.xz",
    ".taz",
    ".tb2",
    ".tbz",
    ".tbz2",
    ".tgz",
    ".tlz",
    ".txz",
    ".tz",
];

fn is_tar_extract(cmd: &str) -> bool {
    if cmd.contains("--extract") {
        return true;
    }

    let parts = pystr::split_ws(cmd);
    parts.len() > 1 && parts[1].contains('x')
}

/// The archive name as typed and the name without its tar extension.
fn tar_file(cmd: &[String]) -> Option<(String, String)> {
    for c in cmd {
        for ext in TAR_EXTENSIONS {
            if c.ends_with(ext) {
                return Some((c.clone(), c[..c.len() - ext.len()].to_string()));
            }
        }
    }
    None
}

fn match_(command: &Command) -> bool {
    for_app(command, &["tar"], |command| {
        !command.script.contains("-C") && is_tar_extract(&command.script) && tar_file(command.script_parts()).is_some()
    })
}

/// `str.format` with named fields, substituting in one pass like Python does.
fn format_named(template: &str, fields: &[(&str, &str)]) -> String {
    let mut result = String::new();
    let mut rest = template;
    'outer: while let Some(start) = rest.find('{') {
        result.push_str(&rest[..start]);
        rest = &rest[start..];
        for (name, value) in fields {
            if let Some(after) = rest.strip_prefix(&format!("{{{name}}}")) {
                result.push_str(value);
                rest = after;
                continue 'outer;
            }
        }
        result.push('{');
        rest = &rest[1..];
    }
    result.push_str(rest);
    result
}

fn get_new_command(command: &Command) -> NewCommand {
    let (_, name) =
        tar_file(command.script_parts()).unwrap_or_else(|| panic!("TypeError: 'NoneType' object is not subscriptable"));
    let dir = shell().quote(&name);
    let template = shell().and_(&["mkdir -p {dir}", "{cmd} -C {dir}"]);
    format_named(&template, &[("dir", &dir), ("cmd", &command.script)]).into()
}

fn archive_names(name: &str) -> Vec<String> {
    let file = std::fs::File::open(os::resolve(name)).unwrap_or_else(|e| os::raise_for(e, name));
    let mut archive = tar::Archive::new(file);
    let entries = archive.entries().unwrap_or_else(|e| panic!("tarfile.ReadError: {e}"));
    let mut names = Vec::new();
    for entry in entries {
        let entry = entry.unwrap_or_else(|e| panic!("tarfile.ReadError: {e}"));
        let path = entry.path().unwrap_or_else(|e| panic!("tarfile.ReadError: {e}"));
        let mut member = path.to_string_lossy().into_owned();
        if entry.header().entry_type().is_dir() || member.ends_with('/') {
            member = member.trim_end_matches('/').to_string();
        }
        names.push(member);
    }
    if names.is_empty() {
        panic!("tarfile.ReadError: empty file");
    }
    names
}

fn side_effect(old_cmd: &Command, _command: &str) {
    let (name, _) =
        tar_file(old_cmd.script_parts()).unwrap_or_else(|| panic!("TypeError: 'NoneType' object is not subscriptable"));
    for file in archive_names(&name) {
        if !pypath::abspath(&file).starts_with(&os::getcwd()) {
            // it's unsafe to overwrite files outside of the current directory
            continue;
        }

        // does not try to remove directories as we cannot know if they
        // already existed before
        let _ = os::remove_file(&file);
    }
}

pub const RULE: RuleDef =
    RuleDef { side_effect: Some(side_effect), ..RuleDef::new("dirty_untar", match_, get_new_command) };

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::*;
    use std::collections::BTreeSet;

    fn listing(path: &str) -> BTreeSet<String> {
        os::listdir(path).unwrap().into_iter().collect()
    }

    fn set(names: &[&str]) -> BTreeSet<String> {
        names.iter().map(|s| s.to_string()).collect()
    }

    fn tar_error(filename: &str) -> TempDir {
        let dir = TempDir::new();
        mock_cwd(&dir.path());

        std::fs::create_dir(dir.join("d")).unwrap();
        let mut builder = tar::Builder::new(std::fs::File::create(dir.join(filename)).unwrap());
        for file in ["a", "b", "c", "d/e"] {
            std::fs::write(dir.join(file), "*").unwrap();
            builder.append_path_with_name(dir.join(file), file).unwrap();
            std::fs::remove_file(dir.join(file)).unwrap();
        }
        builder.finish().unwrap();
        drop(builder);

        tar::Archive::new(std::fs::File::open(dir.join(filename)).unwrap()).unpack(dir.path()).unwrap();

        assert_eq!(listing("."), set(&[filename, "a", "b", "c", "d"]));
        assert_eq!(listing("./d"), set(&["e"]));
        dir
    }

    // (filename as typed by the user, unquoted filename, quoted filename as per shells.quote)
    const FILENAMES: [(&str, &str, &str); 2] =
        [("foo{}", "foo{}", "foo{}"), ("\"foo bar{}\"", "foo bar{}", "'foo bar{}'")];

    const SCRIPTS: [(&str, &str); 3] = [
        ("tar xvf {}", "mkdir -p {dir} && tar xvf {filename} -C {dir}"),
        ("tar -xvf {}", "mkdir -p {dir} && tar -xvf {filename} -C {dir}"),
        ("tar --extract -f {}", "mkdir -p {dir} && tar --extract -f {filename} -C {dir}"),
    ];

    fn each_case(f: impl Fn(&str, &str, &str, &str, &str, &str)) {
        for ext in TAR_EXTENSIONS {
            for (filename, unquoted, quoted) in FILENAMES {
                for (script, fixed) in SCRIPTS {
                    f(ext, filename, unquoted, quoted, script, fixed);
                }
            }
        }
    }

    #[test]
    fn test_match() {
        each_case(|ext, filename, unquoted, _quoted, script, _fixed| {
            let _dir = tar_error(&unquoted.replace("{}", ext));
            let command = script.replace("{}", &filename.replace("{}", ext));
            assert!(match_(&cmd(&command, "")), "{command}");
        });
    }

    #[test]
    fn test_side_effect() {
        each_case(|ext, filename, unquoted, _quoted, script, _fixed| {
            let _dir = tar_error(&unquoted.replace("{}", ext));
            let command = script.replace("{}", &filename.replace("{}", ext));
            side_effect(&cmd(&command, ""), "");
            assert_eq!(listing("."), set(&[&unquoted.replace("{}", ext), "d"]), "{command}");
        });
    }

    #[test]
    fn test_get_new_command() {
        each_case(|ext, filename, unquoted, quoted, script, fixed| {
            let _dir = tar_error(&unquoted.replace("{}", ext));
            let command = script.replace("{}", &filename.replace("{}", ext));
            let expected =
                fixed.replace("{dir}", &quoted.replace("{}", "")).replace("{filename}", &filename.replace("{}", ext));
            assert_eq!(get_new_command(&cmd(&command, "")), expected, "{command}");
        });
    }

    #[test]
    fn not_match_with_target_directory_or_other_commands() {
        assert!(!match_(&cmd("tar xvf foo.tar -C bar", "")));
        assert!(!match_(&cmd("tar cvf foo.tar bar", "")));
        assert!(!match_(&cmd("tar xvf foo.zip", "")));
        assert!(!match_(&cmd("unzip foo.tar", "")));
    }

    #[test]
    fn placeholders_in_quoted_names_are_not_reformatted() {
        let command = cmd("tar xf '{cmd}.tar'", "");
        assert_eq!(get_new_command(&command), "mkdir -p '{cmd}' && tar xf '{cmd}.tar' -C '{cmd}'");
    }

    #[test]
    fn side_effect_keeps_files_outside_cwd() {
        let dir = TempDir::new();
        mock_cwd(&dir.path());
        let outside = TempDir::new();
        let target = outside.join("keep");
        std::fs::write(&target, "x").unwrap();

        let mut builder = tar::Builder::new(std::fs::File::create(dir.join("bad.tar")).unwrap());
        let mut header = tar::Header::new_gnu();
        header.set_size(1);
        header.set_cksum();
        builder.append_data(&mut header, "inside", &b"x"[..]).unwrap();
        builder.finish().unwrap();
        drop(builder);
        std::fs::write(dir.join("inside"), "x").unwrap();

        side_effect(&cmd("tar xf bad.tar", ""), "");
        assert!(!std::path::Path::new(&dir.join("inside")).exists());
        assert!(std::path::Path::new(&target).exists());
    }

    #[test]
    #[should_panic(expected = "FileNotFoundError: [Errno 2] No such file or directory: 'missing.tar'")]
    fn side_effect_missing_archive() {
        let dir = TempDir::new();
        mock_cwd(&dir.path());
        side_effect(&cmd("tar xf missing.tar", ""), "");
    }
}
