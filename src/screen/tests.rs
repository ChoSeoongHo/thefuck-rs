// Expectations in this table were produced by pyte 0.8.2 (Python 3.11, wcwidth 0.9.6) via gen/gen_tests.py.
use super::*;

enum Expect {
    Rows(&'static [&'static str]),
    Raises(&'static str),
}
use Expect::{Raises, Rows};

struct Case {
    name: &'static str,
    columns: usize,
    lines: usize,
    data: &'static str,
    expect: Expect,
}

const CASES: &[Case] = &[
    Case { name: "plain", columns: 10, lines: 2, data: "hello", expect: Rows(&["hello     ", "          "]) },
    Case {
        name: "lf_no_cr",
        columns: 10,
        lines: 3,
        data: "ab\u{a}cd\u{a}ef",
        expect: Rows(&["ab        ", "  cd      ", "    ef    "]),
    },
    Case {
        name: "crlf",
        columns: 10,
        lines: 3,
        data: "ab\u{d}\u{a}cd",
        expect: Rows(&["ab        ", "cd        ", "          "]),
    },
    Case { name: "cr_overwrite", columns: 10, lines: 1, data: "hello\u{d}HE", expect: Rows(&["HEllo     "]) },
    Case { name: "bs", columns: 10, lines: 1, data: "abc\u{8}\u{8}X", expect: Rows(&["aXc       "]) },
    Case { name: "ht", columns: 20, lines: 1, data: "a\u{9}b\u{9}c", expect: Rows(&["a       b       c   "]) },
    Case { name: "ht_end", columns: 10, lines: 1, data: "a\u{9}\u{9}\u{9}b", expect: Rows(&["a        b"]) },
    Case { name: "bel_ignored", columns: 10, lines: 1, data: "a\u{7}b", expect: Rows(&["ab        "]) },
    Case {
        name: "vt_ff_linefeed",
        columns: 10,
        lines: 3,
        data: "a\u{b}b\u{c}c",
        expect: Rows(&["a         ", " b        ", "  c       "]),
    },
    Case { name: "so_si_ignored", columns: 10, lines: 1, data: "a\u{e}b\u{f}c", expect: Rows(&["abc       "]) },
    Case { name: "nul_del_ignored", columns: 10, lines: 1, data: "a\u{0}b\u{7f}c", expect: Rows(&["abc       "]) },
    Case { name: "unprintable_breaks_run", columns: 10, lines: 1, data: "ab\u{1}cd", expect: Rows(&["ab        "]) },
    Case {
        name: "unprintable_separate_run",
        columns: 10,
        lines: 1,
        data: "ab\u{1}\u{a}cd",
        expect: Rows(&["  cd      "]),
    },
    Case { name: "zwj_breaks_run", columns: 10, lines: 1, data: "ab\u{200d}cd", expect: Rows(&["ab        "]) },
    Case { name: "c1_char", columns: 10, lines: 1, data: "ab\u{85}cd", expect: Rows(&["ab        "]) },
    Case { name: "autowrap", columns: 5, lines: 3, data: "abcdefgh", expect: Rows(&["abcde", "fgh  ", "     "]) },
    Case { name: "autowrap_scroll", columns: 4, lines: 2, data: "abcdefghijk", expect: Rows(&["efgh", "ijk "]) },
    Case { name: "noautowrap", columns: 5, lines: 1, data: "\u{1b}[?7labcdefgh", expect: Rows(&["abcdh"]) },
    Case { name: "autowrap_exact", columns: 5, lines: 2, data: "abcde\u{a}f", expect: Rows(&["     ", "f    "]) },
    Case {
        name: "cuu_cud",
        columns: 10,
        lines: 4,
        data: "a\u{a}b\u{a}c\u{1b}[2AX\u{1b}[BY",
        expect: Rows(&["a  X      ", " b  Y     ", "  c       ", "          "]),
    },
    Case { name: "cuf_cub", columns: 10, lines: 1, data: "abc\u{1b}[5DX\u{1b}[2CY", expect: Rows(&["XbcY      "]) },
    Case {
        name: "cnl_cpl",
        columns: 10,
        lines: 4,
        data: "ab\u{1b}[2EX\u{1b}[FY",
        expect: Rows(&["ab        ", "Y         ", "X         ", "          "]),
    },
    Case { name: "cha_hpa", columns: 10, lines: 1, data: "abcdef\u{1b}[3GX\u{1b}[8'Y", expect: Rows(&["abXdef Y  "]) },
    Case {
        name: "cup",
        columns: 10,
        lines: 4,
        data: "\u{1b}[3;4HX\u{1b}[1;1fY\u{1b}[HZ",
        expect: Rows(&["Z         ", "          ", "   X      ", "          "]),
    },
    Case {
        name: "cup_oob",
        columns: 10,
        lines: 3,
        data: "\u{1b}[99;99HX",
        expect: Rows(&["          ", "          ", "         X"]),
    },
    Case {
        name: "vpa_vpr",
        columns: 10,
        lines: 5,
        data: "\u{1b}[3da\u{1b}[1eb",
        expect: Rows(&["          ", "          ", "a         ", " b        ", "          "]),
    },
    Case { name: "hpr", columns: 10, lines: 1, data: "a\u{1b}[3ab", expect: Rows(&["a   b     "]) },
    Case {
        name: "ed0",
        columns: 6,
        lines: 3,
        data: "aaaaaa\u{a}bbbbbb\u{a}cccccc\u{1b}[2;3H\u{1b}[J",
        expect: Rows(&["bbbbbb", "      ", "      "]),
    },
    Case {
        name: "ed1",
        columns: 6,
        lines: 3,
        data: "aaaaaa\u{a}bbbbbb\u{a}cccccc\u{1b}[2;3H\u{1b}[1J",
        expect: Rows(&["      ", "      ", "cccccc"]),
    },
    Case {
        name: "ed2",
        columns: 6,
        lines: 3,
        data: "aaaaaa\u{a}bbbbbb\u{a}cccccc\u{1b}[2J",
        expect: Rows(&["      ", "      ", "      "]),
    },
    Case {
        name: "ed3",
        columns: 6,
        lines: 3,
        data: "aaaaaa\u{a}bbbbbb\u{a}cccccc\u{1b}[3J",
        expect: Rows(&["      ", "      ", "      "]),
    },
    Case { name: "ed_bad", columns: 6, lines: 3, data: "aaa\u{1b}[4J", expect: Raises("UnboundLocalError") },
    Case { name: "el0", columns: 6, lines: 1, data: "abcdef\u{1b}[3G\u{1b}[K", expect: Rows(&["ab    "]) },
    Case { name: "el1", columns: 6, lines: 1, data: "abcdef\u{1b}[3G\u{1b}[1K", expect: Rows(&["   def"]) },
    Case { name: "el2", columns: 6, lines: 1, data: "abcdef\u{1b}[3G\u{1b}[2K", expect: Rows(&["      "]) },
    Case { name: "el_bad", columns: 6, lines: 1, data: "abc\u{1b}[3K", expect: Raises("UnboundLocalError") },
    Case { name: "el_private", columns: 6, lines: 1, data: "abcdef\u{1b}[3G\u{1b}[?K", expect: Rows(&["ab    "]) },
    Case { name: "ich", columns: 8, lines: 1, data: "abcdef\u{1b}[2G\u{1b}[2@", expect: Rows(&["a  bcdef"]) },
    Case {
        name: "ich_overflow",
        columns: 6,
        lines: 1,
        data: "abcdef\u{1b}[2G\u{1b}[3@\u{1b}[1G\u{1b}[2P",
        expect: Rows(&["  bcd "]),
    },
    Case { name: "dch", columns: 8, lines: 1, data: "abcdef\u{1b}[2G\u{1b}[2P", expect: Rows(&["adef    "]) },
    Case { name: "dch_big", columns: 8, lines: 1, data: "abcdef\u{1b}[2G\u{1b}[99P", expect: Rows(&["a       "]) },
    Case { name: "ech", columns: 8, lines: 1, data: "abcdef\u{1b}[2G\u{1b}[3X", expect: Rows(&["a   ef  "]) },
    Case {
        name: "il",
        columns: 5,
        lines: 4,
        data: "a\u{a}b\u{a}c\u{a}d\u{1b}[2;1H\u{1b}[2L",
        expect: Rows(&["a    ", "     ", "     ", " b   "]),
    },
    Case {
        name: "dl",
        columns: 5,
        lines: 4,
        data: "a\u{a}b\u{a}c\u{a}d\u{1b}[2;1H\u{1b}[M",
        expect: Rows(&["a    ", "  c  ", "   d ", "     "]),
    },
    Case {
        name: "dl_stale",
        columns: 5,
        lines: 4,
        data: "a\u{a}b\u{a}\u{a}\u{1b}[1;1H\u{1b}[2M",
        expect: Rows(&["a    ", " b   ", "     ", "     "]),
    },
    Case {
        name: "il_margins",
        columns: 5,
        lines: 5,
        data: "a\u{a}b\u{a}c\u{a}d\u{a}e\u{1b}[2;4r\u{1b}[3;1H\u{1b}[L",
        expect: Rows(&["a    ", " b   ", "     ", "  c  ", "    e"]),
    },
    Case {
        name: "dl_margins",
        columns: 5,
        lines: 5,
        data: "a\u{a}b\u{a}c\u{a}d\u{a}e\u{1b}[2;4r\u{1b}[3;1H\u{1b}[L\u{1b}[M",
        expect: Rows(&["a    ", " b   ", "  c  ", "     ", "    e"]),
    },
    Case {
        name: "decstbm_scroll",
        columns: 5,
        lines: 4,
        data: "\u{1b}[2;3r\u{1b}[2;1Ha\u{a}b\u{a}c\u{a}d",
        expect: Rows(&["     ", "  c  ", "   d ", "     "]),
    },
    Case {
        name: "decstbm_reset",
        columns: 5,
        lines: 3,
        data: "\u{1b}[2;3r\u{1b}[ra\u{a}b\u{a}c\u{a}d",
        expect: Rows(&[" b   ", "  c  ", "   d "]),
    },
    Case {
        name: "decstbm_invalid",
        columns: 5,
        lines: 3,
        data: "\u{1b}[3;3ra\u{a}b\u{a}c\u{a}d",
        expect: Rows(&[" b   ", "  c  ", "   d "]),
    },
    Case {
        name: "ind",
        columns: 5,
        lines: 3,
        data: "a\u{1b}Db\u{1b}Dc\u{1b}Dd",
        expect: Rows(&[" b   ", "  c  ", "   d "]),
    },
    Case { name: "nel", columns: 5, lines: 3, data: "abc\u{1b}Ed", expect: Rows(&["abc  ", "   d ", "     "]) },
    Case {
        name: "ri",
        columns: 5,
        lines: 3,
        data: "a\u{a}b\u{a}c\u{1b}[1;1H\u{1b}MX",
        expect: Rows(&["X    ", "a    ", " b   "]),
    },
    Case {
        name: "ri_mid",
        columns: 5,
        lines: 3,
        data: "a\u{a}b\u{a}c\u{1b}MX",
        expect: Rows(&["a    ", " b X ", "  c  "]),
    },
    Case {
        name: "hts_tbc",
        columns: 20,
        lines: 1,
        data: "\u{1b}[4G\u{1b}H\u{1b}[1G\u{9}x\u{1b}[g\u{1b}[3g\u{1b}[1G\u{9}y",
        expect: Rows(&["   x               y"]),
    },
    Case {
        name: "tbc_clear_one",
        columns: 20,
        lines: 1,
        data: "\u{1b}[9G\u{1b}[g\u{1b}[1G\u{9}\u{9}x",
        expect: Rows(&["                   x"]),
    },
    Case {
        name: "decsc_decrc",
        columns: 10,
        lines: 3,
        data: "ab\u{1b}7\u{a}\u{a}cd\u{1b}8X",
        expect: Rows(&["abX       ", "          ", "  cd      "]),
    },
    Case {
        name: "decrc_empty",
        columns: 10,
        lines: 3,
        data: "ab\u{a}cd\u{1b}8X",
        expect: Rows(&["Xb        ", "  cd      ", "          "]),
    },
    Case { name: "csi_s_u_unmapped", columns: 10, lines: 1, data: "ab\u{1b}[scd", expect: Rows(&["abcd      "]) },
    Case { name: "decaln", columns: 4, lines: 2, data: "ab\u{1b}#8", expect: Rows(&["EEEE", "EEEE"]) },
    Case { name: "sharp_other", columns: 4, lines: 2, data: "ab\u{1b}#3cd", expect: Rows(&["abcd", "    "]) },
    Case { name: "ris", columns: 5, lines: 2, data: "abc\u{a}de\u{1b}cX", expect: Rows(&["X    ", "     "]) },
    Case { name: "lnm", columns: 5, lines: 3, data: "\u{1b}[20hab\u{a}cd", expect: Rows(&["ab   ", "cd   ", "     "]) },
    Case {
        name: "lnm_reset",
        columns: 5,
        lines: 3,
        data: "\u{1b}[20h\u{1b}[20lab\u{a}cd",
        expect: Rows(&["ab   ", "  cd ", "     "]),
    },
    Case { name: "irm", columns: 8, lines: 1, data: "abcdef\u{1b}[2G\u{1b}[4hXY", expect: Rows(&["aXYbcdef"]) },
    Case {
        name: "irm_wide",
        columns: 8,
        lines: 1,
        data: "abcdef\u{1b}[2G\u{1b}[4h\u{4e2d}",
        expect: Rows(&["a\u{4e2d}bcdef"]),
    },
    Case {
        name: "decom",
        columns: 6,
        lines: 5,
        data: "\u{1b}[2;4r\u{1b}[?6h\u{1b}[1;1HX\u{1b}[?6l\u{1b}[1;1HY",
        expect: Rows(&["Y     ", "X     ", "      ", "      ", "      "]),
    },
    Case {
        name: "decom_vpa",
        columns: 6,
        lines: 5,
        data: "\u{1b}[2;4r\u{1b}[?6h\u{1b}[2dX",
        expect: Rows(&["      ", "      ", "X     ", "      ", "      "]),
    },
    Case {
        name: "decom_vpa_nomargins",
        columns: 6,
        lines: 5,
        data: "\u{1b}[?6h\u{1b}[2dX",
        expect: Raises("AssertionError"),
    },
    Case {
        name: "dsr6_decom_nomargins",
        columns: 6,
        lines: 5,
        data: "\u{1b}[?6h\u{1b}[6n",
        expect: Raises("AssertionError"),
    },
    Case {
        name: "dsr",
        columns: 6,
        lines: 2,
        data: "a\u{1b}[5n\u{1b}[6nb\u{1b}[c\u{1b}[?c",
        expect: Rows(&["ab    ", "      "]),
    },
    Case { name: "dsr_two_params", columns: 6, lines: 2, data: "a\u{1b}[5;6n", expect: Raises("TypeError") },
    Case {
        name: "deccolm",
        columns: 80,
        lines: 2,
        data: "ab\u{1b}[?3hcd",
        expect: Rows(&[
            "cd                                                                                                                                  ",
            "                                                                                                                                    ",
        ]),
    },
    Case {
        name: "deccolm_reset",
        columns: 80,
        lines: 2,
        data: "ab\u{1b}[?3hcd\u{1b}[?3lef",
        expect: Rows(&[
            "ef                                                                              ",
            "                                                                                ",
        ]),
    },
    Case {
        name: "deccolm_narrow",
        columns: 10,
        lines: 2,
        data: "ab\u{1b}[?3hcd\u{1b}[?3lef",
        expect: Rows(&["ef        ", "          "]),
    },
    Case {
        name: "decscnm_dectcem",
        columns: 10,
        lines: 1,
        data: "\u{1b}[?5ha\u{1b}[?5l\u{1b}[?25lb\u{1b}[?25h",
        expect: Rows(&["ab        "]),
    },
    Case {
        name: "sgr",
        columns: 10,
        lines: 1,
        data: "\u{1b}[1;31;42mab\u{1b}[0m\u{1b}[38;5;200mc\u{1b}[48;2;1;2;3md\u{1b}[38;5;999me\u{1b}[38m\u{1b}[m",
        expect: Rows(&["abcde     "]),
    },
    Case { name: "sgr_private", columns: 10, lines: 1, data: "a\u{1b}[?1mb", expect: Raises("TypeError") },
    Case { name: "csi_too_many", columns: 10, lines: 1, data: "a\u{1b}[1;2Ab", expect: Raises("TypeError") },
    Case { name: "csi_private_unsupported", columns: 10, lines: 1, data: "a\u{1b}[?1Ab", expect: Raises("TypeError") },
    Case {
        name: "csi_unknown_final",
        columns: 10,
        lines: 1,
        data: "a\u{1b}[5xb\u{1b}[1;2;3zc",
        expect: Rows(&["abc       "]),
    },
    Case {
        name: "csi_intermediate",
        columns: 10,
        lines: 1,
        data: "a\u{1b}[>cb\u{1b}[ qc",
        expect: Rows(&["abc       "]),
    },
    Case { name: "csi_dollar", columns: 10, lines: 1, data: "a\u{1b}[1$pb", expect: Rows(&["ab        "]) },
    Case {
        name: "csi_ctrl_inside",
        columns: 10,
        lines: 2,
        data: "a\u{1b}[1\u{a};2Hb",
        expect: Rows(&["ab        ", "          "]),
    },
    Case { name: "csi_can", columns: 10, lines: 1, data: "a\u{1b}[12\u{18}b", expect: Rows(&["ab        "]) },
    Case { name: "csi_sub", columns: 10, lines: 1, data: "a\u{1b}[12\u{1a}b", expect: Rows(&["ab        "]) },
    Case { name: "csi_c1", columns: 10, lines: 1, data: "a\u{9b}2Cb", expect: Rows(&["a  b      "]) },
    Case {
        name: "csi_big_param",
        columns: 10,
        lines: 3,
        data: "\u{1b}[99999Bx",
        expect: Rows(&["          ", "          ", "x         "]),
    },
    Case { name: "csi_unicode_digit", columns: 10, lines: 1, data: "a\u{1b}[\u{663}Cb", expect: Rows(&["a   b     "]) },
    Case {
        name: "csi_superscript_digit",
        columns: 10,
        lines: 1,
        data: "a\u{1b}[\u{b2}Cb",
        expect: Raises("ValueError"),
    },
    Case {
        name: "csi_superscript_unfinished",
        columns: 10,
        lines: 1,
        data: "a\u{1b}[\u{b2}",
        expect: Rows(&["a         "]),
    },
    Case {
        name: "osc_title_bel",
        columns: 20,
        lines: 1,
        data: "a\u{1b}]0;title\u{7}b",
        expect: Rows(&["ab                  "]),
    },
    Case {
        name: "osc_title_st",
        columns: 20,
        lines: 1,
        data: "a\u{1b}]2;title\u{1b}\\b",
        expect: Rows(&["ab                  "]),
    },
    Case { name: "osc_c1", columns: 20, lines: 1, data: "a\u{9d}0;t\u{9c}b", expect: Rows(&["ab                  "]) },
    Case {
        name: "osc_unterminated",
        columns: 20,
        lines: 2,
        data: "a\u{1b}]0;title\u{a}b",
        expect: Rows(&["a                   ", "                    "]),
    },
    Case { name: "osc_palette", columns: 20, lines: 1, data: "a\u{1b}]Pbc", expect: Rows(&["abc                 "]) },
    Case {
        name: "osc_reset_palette",
        columns: 20,
        lines: 1,
        data: "a\u{1b}]Rb",
        expect: Rows(&["ab                  "]),
    },
    Case {
        name: "osc_esc_inside",
        columns: 20,
        lines: 1,
        data: "a\u{1b}]0;ti\u{1b}xt\u{7}b",
        expect: Rows(&["ab                  "]),
    },
    Case {
        name: "osc_esc_bel",
        columns: 20,
        lines: 1,
        data: "a\u{1b}]0;ti\u{1b}\u{7}tle\u{7}b",
        expect: Rows(&["ab                  "]),
    },
    Case {
        name: "charset_designation",
        columns: 10,
        lines: 1,
        data: "a\u{1b}(0qqq\u{1b})0\u{e}qq\u{f}b",
        expect: Rows(&["aqqqqqb   "]),
    },
    Case { name: "charset_percent", columns: 10, lines: 1, data: "a\u{1b}%Gb\u{1b}%@c", expect: Rows(&["abc       "]) },
    Case { name: "esc_unknown", columns: 10, lines: 1, data: "a\u{1b}Zb\u{1b}\u{a}c", expect: Rows(&["abc       "]) },
    Case { name: "esc_esc", columns: 10, lines: 1, data: "a\u{1b}\u{1b}b", expect: Rows(&["ab        "]) },
    Case { name: "esc_at_end", columns: 10, lines: 1, data: "a\u{1b}", expect: Rows(&["a         "]) },
    Case {
        name: "wide",
        columns: 10,
        lines: 1,
        data: "a\u{4e2d}b\u{6587}c",
        expect: Rows(&["a\u{4e2d}b\u{6587}c   "]),
    },
    Case {
        name: "wide_wrap",
        columns: 5,
        lines: 3,
        data: "abcd\u{4e2d}x",
        expect: Rows(&["abcd\u{4e2d}", "x    ", "     "]),
    },
    Case {
        name: "wide_wrap_noautowrap",
        columns: 5,
        lines: 1,
        data: "\u{1b}[?7labcd\u{4e2d}x",
        expect: Rows(&["abcdx"]),
    },
    Case {
        name: "wide_overwrite_half",
        columns: 6,
        lines: 1,
        data: "\u{4e2d}\u{6587}\u{1b}[2GX",
        expect: Rows(&["\u{4e2d}\u{6587}  "]),
    },
    Case {
        name: "wide_overwrite_stub",
        columns: 6,
        lines: 1,
        data: "\u{4e2d}\u{6587}\u{1b}[1GX",
        expect: Raises("IndexError"),
    },
    Case {
        name: "wide_overwrite_stub2",
        columns: 6,
        lines: 1,
        data: "\u{4e2d}\u{6587}\u{1b}[2GX\u{1b}[3GY",
        expect: Raises("IndexError"),
    },
    Case { name: "wide_col1", columns: 1, lines: 2, data: "\u{4e2d}x", expect: Rows(&["\u{4e2d}", "x"]) },
    Case { name: "emoji", columns: 10, lines: 1, data: "a\u{1f600}b", expect: Rows(&["a\u{1f600}b      "]) },
    Case {
        name: "emoji_zwj",
        columns: 10,
        lines: 1,
        data: "a\u{1f468}\u{200d}\u{1f469}b",
        expect: Rows(&["a\u{1f468}       "]),
    },
    Case {
        name: "emoji_vs16",
        columns: 10,
        lines: 1,
        data: "a\u{2764}\u{fe0f}b",
        expect: Rows(&["a\u{2764}        "]),
    },
    Case { name: "combining", columns: 10, lines: 1, data: "e\u{301}x", expect: Rows(&["\u{e9}x        "]) },
    Case {
        name: "combining_nfc",
        columns: 10,
        lines: 1,
        data: "a\u{300}e\u{301}o\u{308}",
        expect: Rows(&["\u{e0}\u{e9}\u{f6}       "]),
    },
    Case {
        name: "combining_noncompose",
        columns: 10,
        lines: 1,
        data: "x\u{301}\u{302}",
        expect: Rows(&["x\u{301}\u{302}         "]),
    },
    Case {
        name: "combining_order",
        columns: 10,
        lines: 1,
        data: "a\u{323}\u{302}",
        expect: Rows(&["\u{1ead}         "]),
    },
    Case { name: "combining_start", columns: 10, lines: 1, data: "\u{301}a", expect: Rows(&["a         "]) },
    Case { name: "combining_wrap", columns: 3, lines: 2, data: "abc\u{301}d", expect: Rows(&["ab\u{107}", "d  "]) },
    Case {
        name: "combining_line_start",
        columns: 3,
        lines: 2,
        data: "abc\u{a}\u{301}",
        expect: Rows(&["   \u{301}", "   "]),
    },
    Case {
        name: "combining_after_wide",
        columns: 10,
        lines: 1,
        data: "\u{4e2d}\u{301}x",
        expect: Rows(&["\u{4e2d}x       "]),
    },
    Case {
        name: "hangul_jamo",
        columns: 10,
        lines: 1,
        data: "\u{1112}\u{1161}\u{11ab}",
        expect: Rows(&["\u{1112}        "]),
    },
    Case {
        name: "hangul_syllable",
        columns: 10,
        lines: 1,
        data: "\u{d55c}\u{1161}",
        expect: Rows(&["\u{d55c}        "]),
    },
    Case {
        name: "devanagari_virama",
        columns: 10,
        lines: 1,
        data: "\u{915}\u{94d}\u{937}",
        expect: Rows(&["\u{915}\u{94d}\u{937}        "]),
    },
    Case {
        name: "arabic",
        columns: 10,
        lines: 1,
        data: "\u{645}\u{631}\u{62d}\u{628}\u{627}",
        expect: Rows(&["\u{645}\u{631}\u{62d}\u{628}\u{627}     "]),
    },
    Case {
        name: "cjk_punct_ambig",
        columns: 10,
        lines: 1,
        data: "\u{b1}\u{2460}\u{ff21}\u{ff61}",
        expect: Rows(&["\u{b1}\u{2460}\u{ff21}\u{ff61}     "]),
    },
    Case {
        name: "latin1",
        columns: 10,
        lines: 1,
        data: "\u{e9}\u{a0}\u{ff}\u{100}",
        expect: Rows(&["\u{e9}\u{a0}\u{ff}\u{100}      "]),
    },
    Case { name: "zero_cols_text", columns: 3, lines: 1, data: "abcdef", expect: Rows(&["def"]) },
    Case { name: "one_line_scroll", columns: 5, lines: 1, data: "abc\u{a}def", expect: Rows(&["f    "]) },
    Case {
        name: "many_lines",
        columns: 8,
        lines: 3,
        data: "line0\u{a}line1\u{a}line2\u{a}line3\u{a}line4\u{a}line5\u{a}line6\u{a}line7\u{a}line8\u{a}line9\u{a}line10\u{a}line11\u{a}line12\u{a}line13\u{a}line14\u{a}line15\u{a}line16\u{a}line17\u{a}line18\u{a}line19\u{a}",
        expect: Rows(&["        ", "line19  ", "        "]),
    },
    Case {
        name: "long_line",
        columns: 7,
        lines: 4,
        data: "xxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxx",
        expect: Rows(&["xxxxxxx", "xxxxxxx", "xxxxxxx", "xx     "]),
    },
    Case {
        name: "real_log",
        columns: 80,
        lines: 4,
        data: "$ git psuh\u{1b}[m\u{d}\u{a}git: 'psuh' is not a git command.\u{d}\u{a}\u{d}\u{a}The most similar command is\u{d}\u{a}\u{9}push",
        expect: Rows(&[
            "git: 'psuh' is not a git command.                                               ",
            "                                                                                ",
            "The most similar command is                                                     ",
            "        push                                                                    ",
        ]),
    },
    Case {
        name: "color_log",
        columns: 40,
        lines: 3,
        data: "\u{1b}[01;32muser@host\u{1b}[00m:\u{1b}[01;34m~\u{1b}[00m$ ls\u{d}\u{a}\u{1b}[0m\u{1b}[01;34mdir\u{1b}[0m  file\u{d}\u{a}",
        expect: Rows(&[
            "user@host:~$ ls                         ",
            "dir  file                               ",
            "                                        ",
        ]),
    },
    Case {
        name: "bracketed_paste",
        columns: 20,
        lines: 1,
        data: "\u{1b}[?2004hprompt\u{1b}[?2004l",
        expect: Rows(&["prompt              "]),
    },
    Case {
        name: "cursor_pos_bs_erase",
        columns: 20,
        lines: 1,
        data: "abc\u{8}\u{1b}[K",
        expect: Rows(&["ab                  "]),
    },
    Case {
        name: "save_restore_origin",
        columns: 6,
        lines: 5,
        data: "\u{1b}[2;4r\u{1b}[?6h\u{1b}7\u{1b}[?6l\u{1b}8X",
        expect: Rows(&["      ", "X     ", "      ", "      ", "      "]),
    },
    Case {
        name: "save_restore_wrap",
        columns: 6,
        lines: 2,
        data: "\u{1b}[?7l\u{1b}7\u{1b}[?7h\u{1b}8abcdefgh",
        expect: Rows(&["abcdef", "gh    "]),
    },
    Case {
        name: "index_in_margins_below",
        columns: 5,
        lines: 5,
        data: "\u{1b}[2;3r\u{1b}[5;1Ha\u{a}b",
        expect: Rows(&["     ", "     ", " b   ", "     ", "a    "]),
    },
    Case {
        name: "cursor_up_margins",
        columns: 5,
        lines: 5,
        data: "\u{1b}[3;4r\u{1b}[5;1H\u{1b}[9AX",
        expect: Rows(&["     ", "     ", "X    ", "     ", "     "]),
    },
    Case {
        name: "resize_tab",
        columns: 10,
        lines: 1,
        data: "\u{1b}[?3h\u{9}\u{9}\u{9}x",
        expect: Rows(&[
            "                                                                                                                                   x",
        ]),
    },
    Case { name: "esc_ctrl_in_sharp", columns: 5, lines: 1, data: "a\u{1b}#\u{a}b", expect: Rows(&["ab   "]) },
];

fn run(columns: usize, lines: usize, data: &str) -> Result<Vec<String>, String> {
    let data = data.to_string();
    std::panic::catch_unwind(move || display(columns, lines, &data)).map_err(|e| {
        e.downcast_ref::<String>()
            .cloned()
            .or_else(|| e.downcast_ref::<&str>().map(|s| s.to_string()))
            .unwrap_or_default()
    })
}

#[test]
fn python_derived_table() {
    let mut failures = Vec::new();
    for case in CASES {
        let got = run(case.columns, case.lines, case.data);
        let ok = match (&case.expect, &got) {
            (Rows(rows), Ok(g)) => rows.iter().map(|s| s.to_string()).collect::<Vec<_>>() == *g,
            (Raises(name), Err(msg)) => name_of(msg) == *name,
            _ => false,
        };
        if !ok {
            failures.push(format!("{}: got {:?}", case.name, got));
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

fn name_of(msg: &str) -> &str {
    msg.split(':').next().unwrap_or("")
}

/// Differential check against a corpus produced by `gen/corpus.py` (pyte results);
/// set `W6_DIFF_CORPUS` to the JSON path to run it.
#[test]
fn differential_corpus() {
    let Ok(path) = std::env::var("W6_DIFF_CORPUS") else { return };
    let text = std::fs::read_to_string(path).unwrap();
    let cases: serde_json::Value = serde_json::from_str(&text).unwrap();
    let mut bad = 0;
    let mut total = 0;
    for case in cases.as_array().unwrap() {
        total += 1;
        let columns = case["c"].as_u64().unwrap() as usize;
        let lines = case["l"].as_u64().unwrap() as usize;
        let data = case["d"].as_str().unwrap();
        let got = run(columns, lines, data);
        let ok = match (&case["r"], &got) {
            (serde_json::Value::Array(rows), Ok(g)) => {
                rows.iter().map(|v| v.as_str().unwrap().to_string()).collect::<Vec<_>>() == *g
            }
            (serde_json::Value::String(name), Err(msg)) => name_of(msg) == name,
            _ => false,
        };
        if !ok {
            bad += 1;
            if bad <= 10 {
                eprintln!("MISMATCH {columns}x{lines} {:?}\n  py: {}\n  rs: {:?}", data, case["r"], got);
            }
        }
    }
    eprintln!("differential: {total} cases, {bad} mismatches");
    assert_eq!(bad, 0);
}
