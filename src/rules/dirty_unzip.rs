//! Port of `thefuck/rules/dirty_unzip.py`.

use crate::prelude::*;
use crate::pypath;

fn open_archive(file: &str) -> Result<zip::ZipArchive<std::fs::File>, String> {
    let handle = std::fs::File::open(os::resolve(file)).map_err(|e| format!("OSError: {e}"))?;
    zip::ZipArchive::new(handle).map_err(|e| format!("zipfile.BadZipFile: {e}"))
}

fn is_bad_zip(file: &str) -> bool {
    match open_archive(file) {
        Ok(archive) => archive.len() > 1,
        Err(_) => false,
    }
}

fn zip_file(command: &Command) -> Option<String> {
    // unzip works that way:
    // unzip [-flags] file[.zip] [file(s) ...] [-x file(s) ...]
    //                ^          ^ files to unzip from the archive
    //                archive to unzip
    for c in command.script_parts().iter().skip(1) {
        if !c.starts_with('-') {
            return Some(if c.ends_with(".zip") { c.clone() } else { format!("{c}.zip") });
        }
    }
    None
}

fn match_(command: &Command) -> bool {
    for_app(command, &["unzip"], |command| {
        if command.script.contains("-d") {
            return false;
        }

        match zip_file(command) {
            Some(zip_file) => is_bad_zip(&zip_file),
            None => false,
        }
    })
}

fn get_new_command(command: &Command) -> NewCommand {
    let zip_file = zip_file(command).unwrap_or_else(|| panic!("TypeError: 'NoneType' object is not subscriptable"));
    format!("{} -d {}", command.script, shell().quote(&pystr::slice(&zip_file, None, Some(-4)))).into()
}

fn side_effect(old_cmd: &Command, _command: &str) {
    let name = zip_file(old_cmd).unwrap_or_else(|| panic!("AttributeError: 'NoneType' object has no attribute 'seek'"));
    let mut archive = open_archive(&name).unwrap_or_else(|e| panic!("{e}"));
    for i in 0..archive.len() {
        let entry = archive.by_index_raw(i).unwrap_or_else(|e| panic!("zipfile.BadZipFile: {e}"));
        let file = entry.name().unwrap_or_else(|e| panic!("UnicodeDecodeError: {e}")).into_owned();
        if !pypath::abspath(&file).starts_with(&os::getcwd()) {
            // it's unsafe to overwrite files outside of the current directory
            continue;
        }

        // does not try to remove directories as we cannot know if they
        // already existed before
        let _ = os::remove_file(&file);
    }
}

pub const RULE: RuleDef = RuleDef {
    side_effect: Some(side_effect),
    requires_output: false,
    ..RuleDef::new("dirty_unzip", match_, get_new_command)
};

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::*;
    use std::collections::BTreeSet;
    use std::io::Write;

    fn listing(path: &str) -> BTreeSet<String> {
        os::listdir(path).unwrap().into_iter().collect()
    }

    /// `unicodedata.normalize('NFD', ...)` for the only accented character the tests use.
    fn nfd(s: &str) -> String {
        s.replace('é', "e\u{301}")
    }

    fn expected_set(dir_list: &BTreeSet<String>, filename: &str, extra: &[&str]) -> BTreeSet<String> {
        let filename = if dir_list.contains(filename) { filename.to_string() } else { nfd(filename) };
        extra.iter().map(|s| s.to_string()).chain([filename]).collect()
    }

    fn zip_error(filename: &str) -> TempDir {
        let dir = TempDir::new();
        mock_cwd(&dir.path());

        let mut archive = zip::ZipWriter::new(std::fs::File::create(dir.join(filename)).unwrap());
        for (name, content) in [("a", "1"), ("b", "2"), ("c", "3"), ("d/e", "4")] {
            archive.start_file(name, zip::write::SimpleFileOptions::default()).unwrap();
            archive.write_all(content.as_bytes()).unwrap();
        }
        archive.finish().unwrap();

        std::fs::create_dir(dir.join("d")).unwrap();
        for (name, content) in [("a", "1"), ("b", "2"), ("c", "3"), ("d/e", "4")] {
            std::fs::write(dir.join(name), content).unwrap();
        }

        let dir_list = listing(".");
        assert_eq!(dir_list, expected_set(&dir_list, filename, &["a", "b", "c", "d"]));
        assert_eq!(listing("./d"), ["e".to_string()].into_iter().collect());
        dir
    }

    #[test]
    fn test_match() {
        for (script, filename) in [
            ("unzip café", "café.zip"),
            ("unzip café.zip", "café.zip"),
            ("unzip foo", "foo.zip"),
            ("unzip foo.zip", "foo.zip"),
        ] {
            let _dir = zip_error(filename);
            assert!(match_(&cmd(script, "")), "{script}");
        }
    }

    #[test]
    fn test_side_effect() {
        for (script, filename) in [
            ("unzip café", "café.zip"),
            ("unzip café.zip", "café.zip"),
            ("unzip foo", "foo.zip"),
            ("unzip foo.zip", "foo.zip"),
        ] {
            let _dir = zip_error(filename);
            side_effect(&cmd(script, ""), "");

            let dir_list = listing(".");
            assert_eq!(dir_list, expected_set(&dir_list, filename, &["d"]), "{script}");
        }
    }

    #[test]
    fn test_get_new_command() {
        for (script, fixed, filename) in [
            ("unzip café", "unzip café -d 'café'", "café.zip"),
            ("unzip foo", "unzip foo -d foo", "foo.zip"),
            ("unzip 'foo bar.zip'", "unzip 'foo bar.zip' -d 'foo bar'", "foo.zip"),
            ("unzip foo.zip", "unzip foo.zip -d foo", "foo.zip"),
        ] {
            let _dir = zip_error(filename);
            assert_eq!(get_new_command(&cmd(script, "")), fixed, "{script}");
        }
    }

    #[test]
    fn not_match_cases() {
        let _dir = zip_error("foo.zip");
        assert!(!match_(&cmd("unzip foo -d bar", "")));
        assert!(!match_(&cmd("unzip -l", "")));
        assert!(!match_(&cmd("unzip missing", "")));
        assert!(!match_(&cmd("tar foo", "")));

        // a single-file archive is not "bad"
        let mut archive = zip::ZipWriter::new(std::fs::File::create(_dir.join("one.zip")).unwrap());
        archive.start_file("only", zip::write::SimpleFileOptions::default()).unwrap();
        archive.finish().unwrap();
        assert!(!match_(&cmd("unzip one", "")));

        // not a zip file at all
        std::fs::write(_dir.join("junk.zip"), "junk").unwrap();
        assert!(!match_(&cmd("unzip junk", "")));
    }

    #[test]
    fn works_without_output() {
        let _dir = zip_error("foo.zip");
        let mut rule = rule("dirty_unzip");
        rule.requires_output = RULE.requires_output;
        assert!(!rule.requires_output);
        assert!(match_(&Command::with_output("unzip foo", None)));
    }

    #[test]
    #[should_panic(expected = "TypeError")]
    fn get_new_command_without_archive_name() {
        get_new_command(&cmd("unzip -l", ""));
    }
}
