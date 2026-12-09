//! Port of `thefuck/rules/switch_lang.py`.

use crate::prelude::*;
use crate::utils::get_alias;

// Any new keyboard layout must be appended.
const TARGET_LAYOUT: &str = r#"qwertyuiop[]asdfghjkl;'zxcvbnm,./QWERTYUIOP{}ASDFGHJKL:"ZXCVBNM<>?"#;
const GREEK: &str = r#";ςερτυθιοπ[]ασδφγηξκλ΄ζχψωβνμ,./:΅ΕΡΤΥΘΙΟΠ{}ΑΣΔΦΓΗΞΚΛ¨"ΖΧΨΩΒΝΜ<>?"#;
const KOREAN: &str = r#"ㅂㅈㄷㄱㅅㅛㅕㅑㅐㅔ[]ㅁㄴㅇㄹㅎㅗㅓㅏㅣ;'ㅋㅌㅊㅍㅠㅜㅡ,./ㅃㅉㄸㄲㅆㅛㅕㅑㅒㅖ{}ㅁㄴㅇㄹㅎㅗㅓㅏㅣ:"ㅋㅌㅊㅍㅠㅜㅡ<>?"#;
const SOURCE_0: &str = r#"йцукенгшщзхъфывапролджэячсмитьбю.ЙЦУКЕНГШЩЗХЪФЫВАПРОЛДЖЭЯЧСМИТЬБЮ,"#;
const SOURCE_1: &str = r#"йцукенгшщзхїфівапролджєячсмитьбю.ЙЦУКЕНГШЩЗХЇФІВАПРОЛДЖЄЯЧСМИТЬБЮ,"#;
const SOURCE_2: &str = r#"ضصثقفغعهخحجچشسیبلاتنمکگظطزرذدپو./ًٌٍَُِّْ][}{ؤئيإأآة»«:؛كٓژٰ‌ٔء><؟"#;
const SOURCE_3: &str = r#"/'קראטוןםפ][שדגכעיחלךף,זסבהנמצתץ.QWERTYUIOP{}ASDFGHJKL:"ZXCVBNM<>?"#;
const GREEK_TO_TARGET: [(char, char); 79] = [
    (';', 'q'),
    ('ς', 'w'),
    ('ε', 'e'),
    ('ρ', 'r'),
    ('τ', 't'),
    ('υ', 'y'),
    ('θ', 'u'),
    ('ι', 'i'),
    ('ο', 'o'),
    ('π', 'p'),
    ('[', '['),
    (']', ']'),
    ('α', 'a'),
    ('σ', 's'),
    ('δ', 'd'),
    ('φ', 'f'),
    ('γ', 'g'),
    ('η', 'h'),
    ('ξ', 'j'),
    ('κ', 'k'),
    ('λ', 'l'),
    ('΄', '\''),
    ('ζ', 'z'),
    ('χ', 'x'),
    ('ψ', 'c'),
    ('ω', 'v'),
    ('β', 'b'),
    ('ν', 'n'),
    ('μ', 'm'),
    (',', ','),
    ('.', '.'),
    ('/', '/'),
    (':', 'Q'),
    ('΅', 'W'),
    ('Ε', 'E'),
    ('Ρ', 'R'),
    ('Τ', 'T'),
    ('Υ', 'Y'),
    ('Θ', 'U'),
    ('Ι', 'I'),
    ('Ο', 'O'),
    ('Π', 'P'),
    ('{', '{'),
    ('}', '}'),
    ('Α', 'A'),
    ('Σ', 'S'),
    ('Δ', 'D'),
    ('Φ', 'F'),
    ('Γ', 'G'),
    ('Η', 'H'),
    ('Ξ', 'J'),
    ('Κ', 'K'),
    ('Λ', 'L'),
    ('¨', ':'),
    ('"', '"'),
    ('Ζ', 'Z'),
    ('Χ', 'X'),
    ('Ψ', 'C'),
    ('Ω', 'V'),
    ('Β', 'B'),
    ('Ν', 'N'),
    ('Μ', 'M'),
    ('<', '<'),
    ('>', '>'),
    ('?', '?'),
    ('ά', 'a'),
    ('έ', 'e'),
    ('ύ', 'y'),
    ('ί', 'i'),
    ('ό', 'o'),
    ('ή', 'h'),
    ('ώ', 'v'),
    ('Ά', 'A'),
    ('Έ', 'E'),
    ('Ύ', 'Y'),
    ('Ί', 'I'),
    ('Ό', 'O'),
    ('Ή', 'H'),
    ('Ώ', 'V'),
];
const HEAD_LIST: [&str; 19] =
    ["ㄱ", "ㄲ", "ㄴ", "ㄷ", "ㄸ", "ㄹ", "ㅁ", "ㅂ", "ㅃ", "ㅅ", "ㅆ", "ㅇ", "ㅈ", "ㅉ", "ㅊ", "ㅋ", "ㅌ", "ㅍ", "ㅎ"];
const BODY_LIST: [&str; 21] = [
    "ㅏ", "ㅐ", "ㅑ", "ㅒ", "ㅓ", "ㅔ", "ㅕ", "ㅖ", "ㅗ", "ㅘ", "ㅙ", "ㅚ", "ㅛ", "ㅜ", "ㅝ", "ㅞ", "ㅟ", "ㅠ", "ㅡ",
    "ㅢ", "ㅣ",
];
const TAIL_LIST: [&str; 28] = [
    " ", "ㄱ", "ㄲ", "ㄳ", "ㄴ", "ㄵ", "ㄶ", "ㄷ", "ㄹ", "ㄺ", "ㄻ", "ㄼ", "ㄽ", "ㄾ", "ㄿ", "ㅀ", "ㅁ", "ㅂ", "ㅄ",
    "ㅅ", "ㅆ", "ㅇ", "ㅈ", "ㅊ", "ㅋ", "ㅌ", "ㅍ", "ㅎ",
];
const DOUBLE_LIST: [&str; 17] =
    ["ㅘ", "ㅙ", "ㅚ", "ㅝ", "ㅞ", "ㅟ", "ㅢ", "ㄳ", "ㄵ", "ㄶ", "ㄺ", "ㄻ", "ㄼ", "ㄽ", "ㄾ", "ㅀ", "ㅄ"];
const DOUBLE_MOD_LIST: [&str; 17] = [
    "ㅗㅏ", "ㅗㅐ", "ㅗㅣ", "ㅜㅓ", "ㅜㅔ", "ㅜㅣ", "ㅡㅣ", "ㄱㅅ", "ㄴㅈ", "ㄴㅎ", "ㄹㄱ", "ㄹㅁ", "ㄹㅂ", "ㄹㅅ",
    "ㄹㅌ", "ㄹㅎ", "ㅂㅅ",
];

const SOURCE_LAYOUTS: [&str; 6] = [SOURCE_0, SOURCE_1, SOURCE_2, SOURCE_3, GREEK, KOREAN];

fn is_korean_char(ch: char) -> bool {
    ('ㄱ'..='ㅎ').contains(&ch) || ('ㅏ'..='ㅣ').contains(&ch) || ('가'..='힣').contains(&ch)
}

fn get_matched_layout(command: &Command) -> Option<&'static str> {
    // Don't use command.script_parts here: a layout mismatch will likely
    // result in a script that can't be split by shlex.
    let key = format!("{}\u{0}{:?}", command.script, command.output);
    let index = memoize("switch_lang._get_matched_layout", &key, || {
        let cmd: Vec<&str> = command.script.split(' ').collect();
        SOURCE_LAYOUTS.iter().position(|source_layout| {
            cmd.iter().all(|cmd_part| cmd_part.chars().all(|ch| source_layout.contains(ch) || ch == '-' || ch == '_'))
        })
    });
    index.map(|i| SOURCE_LAYOUTS[i])
}

fn switch(ch: char, layout: &str) -> char {
    match layout.chars().position(|c| c == ch) {
        Some(index) => {
            TARGET_LAYOUT.chars().nth(index).unwrap_or_else(|| panic!("IndexError: string index out of range"))
        }
        None => ch,
    }
}

fn switch_command(command: &Command, layout: Option<&str>) -> String {
    // Layouts with a different amount of characters than English.
    if layout == Some(GREEK) {
        return command
            .script
            .chars()
            .map(|ch| GREEK_TO_TARGET.iter().find(|(k, _)| *k == ch).map_or(ch, |(_, v)| *v))
            .collect();
    }
    match layout {
        Some(layout) => command.script.chars().map(|ch| switch(ch, layout)).collect(),
        None if command.script.is_empty() => String::new(),
        None => panic!("TypeError: argument of type 'NoneType' is not iterable"),
    }
}

fn decompose_korean(command: &Command) -> String {
    fn change_double(ch: &str) -> String {
        match DOUBLE_LIST.iter().position(|d| *d == ch) {
            Some(i) => DOUBLE_MOD_LIST[i].to_string(),
            None => ch.to_string(),
        }
    }

    let mut hg_str = String::new();
    for ch in command.script.chars() {
        if ('가'..='힣').contains(&ch) {
            let ord_ch = ch as u32 - '가' as u32;
            let hd = (ord_ch / 588) as usize;
            let bd = ((ord_ch - 588 * hd as u32) / 28) as usize;
            let tl = (ord_ch - 588 * hd as u32 - 28 * bd as u32) as usize;
            for part in [HEAD_LIST[hd], BODY_LIST[bd], TAIL_LIST[tl]] {
                if part != " " {
                    hg_str.push_str(&change_double(part));
                }
            }
        } else {
            hg_str.push_str(&change_double(&ch.to_string()));
        }
    }
    hg_str
}

fn match_(command: &Command) -> bool {
    if !command.output().contains("not found") {
        return false;
    }
    if command.script.chars().any(is_korean_char) {
        return true;
    }

    match get_matched_layout(command) {
        Some(layout) => switch_command(command, Some(layout)) != get_alias(),
        None => false,
    }
}

fn get_new_command(command: &Command) -> NewCommand {
    let command = if command.script.chars().any(is_korean_char) {
        command.update_script(decompose_korean(command))
    } else {
        command.clone()
    };
    let matched_layout = get_matched_layout(&command);
    switch_command(&command, matched_layout).into()
}

pub const RULE: RuleDef = RuleDef::new("switch_lang", match_, get_new_command);

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::*;

    fn not_found(script: &str) -> Command {
        cmd(script, &format!("command not found: {script}"))
    }

    #[test]
    fn test_match() {
        for script in ["фзе-пуе", "λσ", "שפא-עקא", "ךד", "녀애 ㅣㄴ"] {
            assert!(match_(&not_found(script)), "{script}");
        }
    }

    #[test]
    fn test_not_match() {
        for command in [
            not_found("pat-get"),
            not_found("ls"),
            not_found("агсл"),
            cmd("фзе-пуе", "some info"),
            cmd("שפא-עקא", "some info"),
            cmd("녀애 ㅣㄴ", "some info"),
        ] {
            assert!(!match_(&command), "{}", command.script);
        }
    }

    #[test]
    fn test_get_new_command() {
        for (script, new_command) in [
            ("фзе-пуе штыефдд мшь", "apt-get install vim"),
            ("λσ -λα", "ls -la"),
            ("שפא-עקא ןמדאשךך הןצ", "apt-get install vim"),
            ("ךד -ךש", "ls -la"),
            ("멧-ㅎㄷㅅ ㅑㅜㄴㅅ미ㅣ 퍄ㅡ", "apt-get install vim"),
            ("ㅣㄴ -ㅣㅁ", "ls -la"),
            ("ㅔㅁㅅ촤", "patchk"),
        ] {
            assert_eq!(get_new_command(&cmd(script, "")), new_command, "{script}");
        }
    }

    #[test]
    fn test_python_reference_cases() {
        for (script, new_command) in [
            ("", ""),
            ("  ", "  "),
            ("ЙЦ ук", "QW er"),
            ("λσ ΄", "ls '"),
            ("녀애", "sudo"),
            ("ㅔㅁㅅ촤 값 읅", "patchk rkqt dmfr"),
            ("한글 ㅏ", "gksrmf k"),
            ("ㅘㄳ", "hkrt"),
            ("ضصث", "qwe"),
            ("שפא-עקא", "apt-get"),
            ("фзе  пуе", "apt  get"),
        ] {
            assert!(match_(&not_found(script)), "{script}");
            assert_eq!(get_new_command(&cmd(script, "command not found")), new_command, "{script}");
        }
    }

    #[test]
    fn test_no_layout() {
        for script in ["ά έ ύ", "ç"] {
            assert!(!match_(&not_found(script)), "{script}");
        }
    }

    #[test]
    #[should_panic(expected = "TypeError: argument of type 'NoneType' is not iterable")]
    fn test_get_new_command_without_layout() {
        get_new_command(&cmd("ά έ ύ", "command not found"));
    }

    #[test]
    fn layout_tables_match_python_lengths() {
        assert_eq!(TARGET_LAYOUT.chars().count(), 66);
        for (layout, expected) in SOURCE_LAYOUTS.iter().zip([66, 66, 66, 66, 65, 66]) {
            assert_eq!(layout.chars().count(), expected);
        }
    }
}
