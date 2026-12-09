//! Terminal screen emulation used to render logged output (port of `pyte` 0.8.2:
//! `pyte.Screen` + `pyte.Stream`, with wcwidth 0.9.6 widths).
//!
//! `Stream` runs with `use_utf8 = True`, so `SO`/`SI` and `ESC ( x` / `ESC ) x` are consumed
//! without effect and the (identity) Latin-1 `G0` charset is always active; attributes (SGR)
//! never influence `display`. Where Python would raise (`TypeError`, `ValueError`,
//! `UnboundLocalError`, `AssertionError`, `IndexError`) this port panics with the same prefix.

mod tables;

use std::collections::{BTreeSet, HashMap, HashSet};
use tables::{CCC, COMPOSE, DECIMAL_RUNS, NFD, OTHER_DIGITS, WIDTH};

fn in_ranges<T: Copy>(table: &[(u32, u32, T)], cp: u32) -> Option<T> {
    let idx = table.partition_point(|&(_, end, _)| end < cp);
    table.get(idx).filter(|&&(start, _, _)| start <= cp).map(|&(_, _, v)| v)
}

fn wcwidth(c: char) -> i64 {
    in_ranges(WIDTH, c as u32).map_or(1, i64::from)
}

fn combining(c: char) -> u8 {
    in_ranges(CCC, c as u32).unwrap_or(0)
}

fn is_digit(c: char) -> bool {
    let cp = c as u32;
    let hit = |t: &[(u32, u32)]| {
        let idx = t.partition_point(|&(_, end)| end < cp);
        t.get(idx).is_some_and(|&(start, _)| start <= cp)
    };
    hit(DECIMAL_RUNS) || hit(OTHER_DIGITS)
}

fn decimal_value(c: char) -> Option<i64> {
    let cp = c as u32;
    let idx = DECIMAL_RUNS.partition_point(|&(_, end)| end < cp);
    DECIMAL_RUNS.get(idx).filter(|&&(start, _)| start <= cp).map(|&(start, _)| i64::from((cp - start) % 10))
}

const S_BASE: u32 = 0xAC00;
const L_BASE: u32 = 0x1100;
const V_BASE: u32 = 0x1161;
const T_BASE: u32 = 0x11A7;
const L_COUNT: u32 = 19;
const V_COUNT: u32 = 21;
const T_COUNT: u32 = 28;
const N_COUNT: u32 = V_COUNT * T_COUNT;
const S_COUNT: u32 = L_COUNT * N_COUNT;

fn decompose_into(c: u32, out: &mut Vec<u32>) {
    if (S_BASE..S_BASE + S_COUNT).contains(&c) {
        let s = c - S_BASE;
        out.push(L_BASE + s / N_COUNT);
        out.push(V_BASE + (s % N_COUNT) / T_COUNT);
        if !s.is_multiple_of(T_COUNT) {
            out.push(T_BASE + s % T_COUNT);
        }
    } else if let Ok(i) = NFD.binary_search_by_key(&c, |&(cp, _)| cp) {
        out.extend_from_slice(NFD[i].1);
    } else {
        out.push(c);
    }
}

fn ccc_of(c: u32) -> u8 {
    char::from_u32(c).map_or(0, combining)
}

fn compose_pair(a: u32, b: u32) -> Option<u32> {
    if (L_BASE..L_BASE + L_COUNT).contains(&a) && (V_BASE..V_BASE + V_COUNT).contains(&b) {
        return Some(S_BASE + ((a - L_BASE) * V_COUNT + (b - V_BASE)) * T_COUNT);
    }
    if (S_BASE..S_BASE + S_COUNT).contains(&a)
        && (a - S_BASE).is_multiple_of(T_COUNT)
        && (T_BASE + 1..T_BASE + T_COUNT).contains(&b)
    {
        return Some(a + (b - T_BASE));
    }
    COMPOSE.binary_search_by_key(&(a, b), |&(x, y, _)| (x, y)).ok().map(|i| COMPOSE[i].2)
}

/// `unicodedata.normalize("NFC", s)`.
fn nfc(s: &str) -> String {
    let mut d = Vec::new();
    for c in s.chars() {
        decompose_into(c as u32, &mut d);
    }
    let mut i = 0;
    while i < d.len() {
        if ccc_of(d[i]) == 0 {
            i += 1;
            continue;
        }
        let mut j = i;
        while j < d.len() && ccc_of(d[j]) != 0 {
            j += 1;
        }
        d[i..j].sort_by_key(|&c| ccc_of(c));
        i = j;
    }
    let mut out: Vec<u32> = Vec::with_capacity(d.len());
    let mut starter: Option<usize> = None;
    let mut last_cc: i32 = -1;
    for &c in &d {
        let cc = i32::from(ccc_of(c));
        if let Some(si) = starter
            && (last_cc == -1 || last_cc < cc)
            && let Some(comp) = compose_pair(out[si], c)
        {
            out[si] = comp;
            continue;
        }
        if cc == 0 {
            starter = Some(out.len());
            last_cc = -1;
        } else {
            last_cc = cc;
        }
        out.push(c);
    }
    out.into_iter().filter_map(char::from_u32).collect()
}

const DECOM: i64 = 6 << 5;
const DECAWM: i64 = 7 << 5;
const DECCOLM: i64 = 3 << 5;
const DECTCEM: i64 = 25 << 5;
const LNM: i64 = 20;
const IRM: i64 = 4;

type Line = HashMap<i64, String>;

fn cell(line: &Line, x: i64) -> String {
    line.get(&x).cloned().unwrap_or_else(|| " ".to_string())
}

#[derive(Clone, Copy)]
struct Savepoint {
    x: i64,
    y: i64,
    origin: bool,
    wrap: bool,
}

struct Screen {
    columns: i64,
    lines: i64,
    buffer: HashMap<i64, Line>,
    margins: Option<(i64, i64)>,
    mode: HashSet<i64>,
    tabstops: BTreeSet<i64>,
    x: i64,
    y: i64,
    savepoints: Vec<Savepoint>,
    saved_columns: Option<i64>,
}

fn default_mode() -> HashSet<i64> {
    [DECAWM, DECTCEM].into_iter().collect()
}

impl Screen {
    fn new(columns: i64, lines: i64) -> Screen {
        let mut s = Screen {
            columns,
            lines,
            buffer: HashMap::new(),
            margins: None,
            mode: default_mode(),
            tabstops: BTreeSet::new(),
            x: 0,
            y: 0,
            savepoints: Vec::new(),
            saved_columns: None,
        };
        s.reset();
        s
    }

    fn line(&mut self, y: i64) -> &mut Line {
        self.buffer.entry(y).or_default()
    }

    fn reset(&mut self) {
        self.buffer.clear();
        self.margins = None;
        self.mode = default_mode();
        self.tabstops = (8..self.columns).step_by(8).collect();
        self.x = 0;
        self.y = 0;
        self.cursor_position(None, None);
        self.saved_columns = None;
    }

    fn display(&mut self) -> Vec<String> {
        let mut rows = Vec::with_capacity(self.lines.max(0) as usize);
        for y in 0..self.lines {
            let columns = self.columns;
            let line = self.line(y);
            let mut row = String::new();
            let mut is_wide_char = false;
            for x in 0..columns {
                if is_wide_char {
                    is_wide_char = false;
                    continue;
                }
                let ch = cell(line, x);
                let mut it = ch.chars();
                let first = it.next().unwrap_or_else(|| panic!("IndexError: string index out of range"));
                assert!(it.map(wcwidth).sum::<i64>() == 0, "AssertionError");
                is_wide_char = wcwidth(first) == 2;
                row.push_str(&ch);
            }
            rows.push(row);
        }
        rows
    }

    fn resize(&mut self, lines: Option<i64>, columns: Option<i64>) {
        let lines = lines.filter(|&v| v != 0).unwrap_or(self.lines);
        let columns = columns.filter(|&v| v != 0).unwrap_or(self.columns);
        if lines == self.lines && columns == self.columns {
            return;
        }
        if lines < self.lines {
            self.save_cursor();
            self.cursor_position(Some(0), Some(0));
            self.delete_lines(Some(self.lines - lines));
            self.restore_cursor();
        }
        if columns < self.columns {
            let old = self.columns;
            for line in self.buffer.values_mut() {
                for x in columns..old {
                    line.remove(&x);
                }
            }
        }
        self.lines = lines;
        self.columns = columns;
        self.set_margins(None, None);
    }

    fn set_margins(&mut self, top: Option<i64>, bottom: Option<i64>) {
        if (top.is_none() || top == Some(0)) && bottom.is_none() {
            self.margins = None;
            return;
        }
        let margins = self.margins.unwrap_or((0, self.lines - 1));
        let top = match top {
            None => margins.0,
            Some(t) => 0.max((t - 1).min(self.lines - 1)),
        };
        let bottom = match bottom {
            None => margins.1,
            Some(b) => 0.max((b - 1).min(self.lines - 1)),
        };
        if bottom - top >= 1 {
            self.margins = Some((top, bottom));
            self.cursor_position(None, None);
        }
    }

    fn set_mode(&mut self, modes: &[i64], private: bool) {
        let list: Vec<i64> = if private { modes.iter().map(|m| m << 5).collect() } else { modes.to_vec() };
        self.mode.extend(list.iter().copied());
        if list.contains(&DECCOLM) {
            self.saved_columns = Some(self.columns);
            self.resize(None, Some(132));
            self.erase_in_display(2);
            self.cursor_position(None, None);
        }
        if list.contains(&DECOM) {
            self.cursor_position(None, None);
        }
    }

    fn reset_mode(&mut self, modes: &[i64], private: bool) {
        let list: Vec<i64> = if private { modes.iter().map(|m| m << 5).collect() } else { modes.to_vec() };
        for m in &list {
            self.mode.remove(m);
        }
        if list.contains(&DECCOLM) {
            if self.columns == 132
                && let Some(saved) = self.saved_columns
            {
                self.resize(None, Some(saved));
                self.saved_columns = None;
            }
            self.erase_in_display(2);
            self.cursor_position(None, None);
        }
        if list.contains(&DECOM) {
            self.cursor_position(None, None);
        }
    }

    fn draw(&mut self, data: &str) {
        for ch in data.chars() {
            let width = wcwidth(ch);
            if self.x == self.columns {
                if self.mode.contains(&DECAWM) {
                    self.carriage_return();
                    self.linefeed();
                } else if width > 0 {
                    self.x -= width;
                }
            }
            if self.mode.contains(&IRM) && width > 0 {
                self.insert_characters(Some(width));
            }
            let (x, y, columns) = (self.x, self.y, self.columns);
            let line = self.line(y);
            if width == 1 {
                line.insert(x, ch.to_string());
            } else if width == 2 {
                line.insert(x, ch.to_string());
                if x + 1 < columns {
                    line.insert(x + 1, String::new());
                }
            } else if width == 0 && combining(ch) != 0 {
                if x != 0 {
                    let last = cell(line, x - 1);
                    line.insert(x - 1, nfc(&format!("{last}{ch}")));
                } else if y != 0 {
                    let last = cell(self.line(y - 1), columns - 1);
                    let merged = nfc(&format!("{last}{ch}"));
                    self.line(y - 1).insert(columns - 1, merged);
                }
            } else {
                break;
            }
            if width > 0 {
                self.x = (self.x + width).min(self.columns);
            }
        }
    }

    fn carriage_return(&mut self) {
        self.x = 0;
    }

    fn margins_or_full(&self) -> (i64, i64) {
        self.margins.unwrap_or((0, self.lines - 1))
    }

    fn index(&mut self) {
        let (top, bottom) = self.margins_or_full();
        if self.y == bottom {
            for y in top..bottom {
                let l = self.buffer.remove(&(y + 1)).unwrap_or_default();
                self.buffer.insert(y, l);
            }
            self.buffer.remove(&bottom);
        } else {
            self.cursor_down(None);
        }
    }

    fn reverse_index(&mut self) {
        let (top, bottom) = self.margins_or_full();
        if self.y == top {
            for y in ((top + 1)..=bottom).rev() {
                let l = self.buffer.remove(&(y - 1)).unwrap_or_default();
                self.buffer.insert(y, l);
            }
            self.buffer.remove(&top);
        } else {
            self.cursor_up(None);
        }
    }

    fn linefeed(&mut self) {
        self.index();
        if self.mode.contains(&LNM) {
            self.carriage_return();
        }
    }

    fn tab(&mut self) {
        self.x = self.tabstops.iter().copied().find(|&s| self.x < s).unwrap_or(self.columns - 1);
    }

    fn backspace(&mut self) {
        self.cursor_back(None);
    }

    fn save_cursor(&mut self) {
        self.savepoints.push(Savepoint {
            x: self.x,
            y: self.y,
            origin: self.mode.contains(&DECOM),
            wrap: self.mode.contains(&DECAWM),
        });
    }

    fn restore_cursor(&mut self) {
        if let Some(sp) = self.savepoints.pop() {
            if sp.origin {
                self.set_mode(&[DECOM], false);
            }
            if sp.wrap {
                self.set_mode(&[DECAWM], false);
            }
            self.x = sp.x;
            self.y = sp.y;
            self.ensure_hbounds();
            self.ensure_vbounds(Some(true));
        } else {
            self.reset_mode(&[DECOM], false);
            self.cursor_position(None, None);
        }
    }

    fn insert_lines(&mut self, count: Option<i64>) {
        let count = count.filter(|&c| c != 0).unwrap_or(1);
        let (top, bottom) = self.margins_or_full();
        if top <= self.y && self.y <= bottom {
            let mut y = bottom;
            while y >= self.y {
                if y + count <= bottom {
                    if let Some(l) = self.buffer.remove(&y) {
                        self.buffer.insert(y + count, l);
                    }
                } else {
                    self.buffer.remove(&y);
                }
                y -= 1;
            }
            self.carriage_return();
        }
    }

    fn delete_lines(&mut self, count: Option<i64>) {
        let count = count.filter(|&c| c != 0).unwrap_or(1);
        let (top, bottom) = self.margins_or_full();
        if top <= self.y && self.y <= bottom {
            for y in self.y..=bottom {
                if y + count <= bottom {
                    if let Some(l) = self.buffer.remove(&(y + count)) {
                        self.buffer.insert(y, l);
                    }
                } else {
                    self.buffer.remove(&y);
                }
            }
            self.carriage_return();
        }
    }

    fn insert_characters(&mut self, count: Option<i64>) {
        let count = count.filter(|&c| c != 0).unwrap_or(1);
        let (cx, columns, y) = (self.x, self.columns, self.y);
        let line = self.line(y);
        let mut x = columns;
        while x >= cx {
            if x + count <= columns {
                let v = cell(line, x);
                line.insert(x + count, v);
            }
            line.remove(&x);
            x -= 1;
        }
    }

    fn delete_characters(&mut self, count: Option<i64>) {
        let count = count.filter(|&c| c != 0).unwrap_or(1);
        let (cx, columns, y) = (self.x, self.columns, self.y);
        let line = self.line(y);
        for x in cx..columns {
            if x + count <= columns {
                let v = line.remove(&(x + count)).unwrap_or_else(|| " ".to_string());
                line.insert(x, v);
            } else {
                line.remove(&x);
            }
        }
    }

    fn erase_characters(&mut self, count: Option<i64>) {
        let count = count.filter(|&c| c != 0).unwrap_or(1);
        let (cx, columns, y) = (self.x, self.columns, self.y);
        let line = self.line(y);
        for x in cx..(cx + count).min(columns) {
            line.insert(x, " ".to_string());
        }
    }

    fn erase_in_line(&mut self, how: i64) {
        let (lo, hi) = match how {
            0 => (self.x, self.columns),
            1 => (0, self.x + 1),
            2 => (0, self.columns),
            _ => panic!(
                "UnboundLocalError: cannot access local variable 'interval' where it is not associated with a value"
            ),
        };
        let y = self.y;
        let line = self.line(y);
        for x in lo..hi {
            line.insert(x, " ".to_string());
        }
    }

    fn erase_in_display(&mut self, how: i64) {
        let (lo, hi) = match how {
            0 => (self.y + 1, self.lines),
            1 => (0, self.y),
            2 | 3 => (0, self.lines),
            _ => panic!(
                "UnboundLocalError: cannot access local variable 'interval' where it is not associated with a value"
            ),
        };
        for y in lo..hi {
            for v in self.line(y).values_mut() {
                *v = " ".to_string();
            }
        }
        if how == 0 || how == 1 {
            self.erase_in_line(how);
        }
    }

    fn clear_tab_stop(&mut self, how: i64) {
        if how == 0 {
            self.tabstops.remove(&self.x);
        } else if how == 3 {
            self.tabstops.clear();
        }
    }

    fn ensure_hbounds(&mut self) {
        self.x = self.x.max(0).min(self.columns - 1);
    }

    fn ensure_vbounds(&mut self, use_margins: Option<bool>) {
        let (top, bottom) = match self.margins {
            Some(m) if use_margins == Some(true) || self.mode.contains(&DECOM) => m,
            _ => (0, self.lines - 1),
        };
        self.y = top.max(self.y).min(bottom);
    }

    fn cursor_up(&mut self, count: Option<i64>) {
        let (top, _) = self.margins_or_full();
        self.y = (self.y - count.filter(|&c| c != 0).unwrap_or(1)).max(top);
    }

    fn cursor_up1(&mut self, count: Option<i64>) {
        self.cursor_up(count);
        self.carriage_return();
    }

    fn cursor_down(&mut self, count: Option<i64>) {
        let (_, bottom) = self.margins_or_full();
        self.y = (self.y + count.filter(|&c| c != 0).unwrap_or(1)).min(bottom);
    }

    fn cursor_down1(&mut self, count: Option<i64>) {
        self.cursor_down(count);
        self.carriage_return();
    }

    fn cursor_back(&mut self, count: Option<i64>) {
        if self.x == self.columns {
            self.x -= 1;
        }
        self.x -= count.filter(|&c| c != 0).unwrap_or(1);
        self.ensure_hbounds();
    }

    fn cursor_forward(&mut self, count: Option<i64>) {
        self.x += count.filter(|&c| c != 0).unwrap_or(1);
        self.ensure_hbounds();
    }

    fn cursor_position(&mut self, line: Option<i64>, column: Option<i64>) {
        let column = column.filter(|&c| c != 0).unwrap_or(1) - 1;
        let mut line = line.filter(|&c| c != 0).unwrap_or(1) - 1;
        if let Some((top, bottom)) = self.margins
            && self.mode.contains(&DECOM)
        {
            line += top;
            if !(top <= line && line <= bottom) {
                return;
            }
        }
        self.x = column;
        self.y = line;
        self.ensure_hbounds();
        self.ensure_vbounds(None);
    }

    fn cursor_to_column(&mut self, column: Option<i64>) {
        self.x = column.filter(|&c| c != 0).unwrap_or(1) - 1;
        self.ensure_hbounds();
    }

    fn cursor_to_line(&mut self, line: Option<i64>) {
        self.y = line.filter(|&c| c != 0).unwrap_or(1) - 1;
        if self.mode.contains(&DECOM) {
            let (top, _) = self.margins.unwrap_or_else(|| panic!("AssertionError"));
            self.y += top;
        }
        self.ensure_vbounds(None);
    }

    fn alignment_display(&mut self) {
        for y in 0..self.lines {
            for x in 0..self.columns {
                self.line(y).insert(x, "E".to_string());
            }
        }
    }

    fn report_device_status(&mut self, mode: i64) {
        if mode == 6 && self.mode.contains(&DECOM) && self.margins.is_none() {
            panic!("AssertionError");
        }
    }
}

enum State {
    Ground,
    Esc,
    Sharp,
    OneChar,
    Csi { params: Vec<i64>, current: String, private: bool },
    OscCode,
    OscParam { esc: bool },
}

fn is_text_char(c: char) -> bool {
    !matches!(c, '\x1b' | '\u{9b}' | '\0' | '\x7f' | '\u{9d}' | '\x07'..='\x0f')
}

fn type_error(name: &str) -> ! {
    panic!("TypeError: {name}() got an unexpected argument")
}

struct Stream {
    screen: Screen,
    state: State,
}

impl Stream {
    fn new(screen: Screen) -> Stream {
        Stream { screen, state: State::Ground }
    }

    fn feed(&mut self, data: &str) {
        let chars: Vec<char> = data.chars().collect();
        let mut i = 0;
        while i < chars.len() {
            if matches!(self.state, State::Ground) && is_text_char(chars[i]) {
                let start = i;
                while i < chars.len() && is_text_char(chars[i]) {
                    i += 1;
                }
                let run: String = chars[start..i].iter().collect();
                self.screen.draw(&run);
            } else {
                self.send(chars[i]);
                i += 1;
            }
        }
    }

    fn basic(&mut self, c: char) {
        match c {
            '\x08' => self.screen.backspace(),
            '\x09' => self.screen.tab(),
            '\n' | '\x0b' | '\x0c' => self.screen.linefeed(),
            '\r' => self.screen.carriage_return(),
            _ => {}
        }
    }

    fn send(&mut self, c: char) {
        let state = std::mem::replace(&mut self.state, State::Ground);
        match state {
            State::Ground => match c {
                '\x1b' => self.state = State::Esc,
                '\x07'..='\x0f' => self.basic(c),
                '\u{9b}' => self.state = State::Csi { params: Vec::new(), current: String::new(), private: false },
                '\u{9d}' => self.state = State::OscCode,
                '\0' | '\x7f' => {}
                _ => self.screen.draw(c.encode_utf8(&mut [0; 4])),
            },
            State::Esc => match c {
                '[' => self.state = State::Csi { params: Vec::new(), current: String::new(), private: false },
                ']' => self.state = State::OscCode,
                '#' => self.state = State::Sharp,
                '%' | '(' | ')' => self.state = State::OneChar,
                'c' => self.screen.reset(),
                'D' => self.screen.index(),
                'E' => self.screen.linefeed(),
                'M' => self.screen.reverse_index(),
                'H' => {
                    let x = self.screen.x;
                    self.screen.tabstops.insert(x);
                }
                '7' => self.screen.save_cursor(),
                '8' => self.screen.restore_cursor(),
                _ => {}
            },
            State::Sharp => {
                if c == '8' {
                    self.screen.alignment_display();
                }
            }
            State::OneChar => {}
            State::OscCode => {
                if c != 'R' && c != 'P' {
                    self.state = State::OscParam { esc: false };
                }
            }
            State::OscParam { esc } => {
                if esc {
                    if c != '\\' {
                        self.state = State::OscParam { esc: false };
                    }
                } else if c == '\x1b' {
                    self.state = State::OscParam { esc: true };
                } else if c != '\u{9c}' && c != '\x07' {
                    self.state = State::OscParam { esc: false };
                }
            }
            State::Csi { mut params, mut current, mut private } => {
                if c == '?' {
                    private = true;
                } else if matches!(c, '\x07'..='\x0d') {
                    self.basic(c);
                } else if c == ' ' || c == '>' {
                    // secondary DA is not supported
                } else if c == '\x18' || c == '\x1a' {
                    self.screen.draw(c.encode_utf8(&mut [0; 4]));
                    return;
                } else if is_digit(c) {
                    current.push(c);
                } else if c == '$' {
                    self.state = State::OneChar;
                    return;
                } else {
                    params.push(parse_param(&current));
                    if c == ';' {
                        current.clear();
                    } else {
                        self.csi_dispatch(c, &params, private);
                        return;
                    }
                }
                self.state = State::Csi { params, current, private };
            }
        }
    }

    fn csi_dispatch(&mut self, c: char, p: &[i64], private: bool) {
        let first = Some(p[0]);
        let second = p.get(1).copied();
        let check = |name: &str, max: usize, kw_ok: bool| {
            if p.len() > max || (private && !kw_ok) {
                type_error(name);
            }
        };
        let s = &mut self.screen;
        match c {
            '@' => {
                check("insert_characters", 1, false);
                s.insert_characters(first);
            }
            'A' => {
                check("cursor_up", 1, false);
                s.cursor_up(first);
            }
            'B' | 'e' => {
                check("cursor_down", 1, false);
                s.cursor_down(first);
            }
            'C' | 'a' => {
                check("cursor_forward", 1, false);
                s.cursor_forward(first);
            }
            'D' => {
                check("cursor_back", 1, false);
                s.cursor_back(first);
            }
            'E' => {
                check("cursor_down1", 1, false);
                s.cursor_down1(first);
            }
            'F' => {
                check("cursor_up1", 1, false);
                s.cursor_up1(first);
            }
            'G' | '\'' => {
                check("cursor_to_column", 1, false);
                s.cursor_to_column(first);
            }
            'H' | 'f' => {
                check("cursor_position", 2, false);
                s.cursor_position(first, second);
            }
            'J' => s.erase_in_display(p[0]),
            'K' => {
                check("erase_in_line", if private { 1 } else { 2 }, true);
                s.erase_in_line(p[0]);
            }
            'L' => {
                check("insert_lines", 1, false);
                s.insert_lines(first);
            }
            'M' => {
                check("delete_lines", 1, false);
                s.delete_lines(first);
            }
            'P' => {
                check("delete_characters", 1, false);
                s.delete_characters(first);
            }
            'X' => {
                check("erase_characters", 1, false);
                s.erase_characters(first);
            }
            'c' => check("report_device_attributes", 1, true),
            'd' => {
                check("cursor_to_line", 1, false);
                s.cursor_to_line(first);
            }
            'g' => {
                check("clear_tab_stop", 1, false);
                s.clear_tab_stop(p[0]);
            }
            'h' => s.set_mode(p, private),
            'l' => s.reset_mode(p, private),
            'm' => check("select_graphic_rendition", usize::MAX, false),
            'n' => {
                check("report_device_status", 1, false);
                s.report_device_status(p[0]);
            }
            'r' => {
                check("set_margins", 2, false);
                s.set_margins(first, second);
            }
            _ => {}
        }
    }
}

fn parse_param(current: &str) -> i64 {
    let mut v: i64 = 0;
    for c in current.chars() {
        let d = decimal_value(c)
            .unwrap_or_else(|| panic!("ValueError: invalid literal for int() with base 10: '{current}'"));
        v = (v * 10 + d).min(9999);
    }
    v.min(9999)
}

/// `pyte.Screen(columns, lines)` fed with `data` through `pyte.Stream`;
/// returns `screen.display`.
pub fn display(columns: usize, lines: usize, data: &str) -> Vec<String> {
    let mut stream = Stream::new(Screen::new(columns as i64, lines as i64));
    stream.feed(data);
    stream.screen.display()
}

#[cfg(test)]
mod tests;
