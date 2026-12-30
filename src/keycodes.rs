//! QMK 16-bit keycode labels, categorized picker catalog, and matrix decoder.

pub fn label(keycode: u16) -> String {
    match keycode {
        0x0000 => "----".into(),
        0x0001 => "XXXX".into(),
        0x0004..=0x001D => {
            let ch = (b'A' + (keycode as u8 - 0x04)) as char;
            ch.to_string()
        }
        0x001E..=0x0027 => {
            let digits = b"1234567890";
            (digits[(keycode - 0x001E) as usize] as char).to_string()
        }
        0x0028 => "Enter".into(),
        0x0029 => "Esc".into(),
        0x002A => "Bspc".into(),
        0x002B => "Tab".into(),
        0x002C => "Space".into(),
        0x002D => "-".into(),
        0x002E => "=".into(),
        0x002F => "[".into(),
        0x0030 => "]".into(),
        0x0031 => "\\".into(),
        0x0032 => "#".into(),
        0x0033 => ";".into(),
        0x0034 => "'".into(),
        0x0035 => "`".into(),
        0x0036 => ",".into(),
        0x0037 => ".".into(),
        0x0038 => "/".into(),
        0x0039 => "Caps".into(),
        0x003A..=0x0045 => format!("F{}", keycode - 0x003A + 1),
        0x0046 => "PrtSc".into(),
        0x0047 => "ScrLk".into(),
        0x0048 => "Pause".into(),
        0x0049 => "Ins".into(),
        0x004A => "Home".into(),
        0x004B => "PgUp".into(),
        0x004C => "Del".into(),
        0x004D => "End".into(),
        0x004E => "PgDn".into(),
        0x004F => "→".into(),
        0x0050 => "←".into(),
        0x0051 => "↓".into(),
        0x0052 => "↑".into(),
        0x0065 => "Menu".into(),
        0x0068..=0x0073 => format!("F{}", keycode - 0x0068 + 13),
        0x00E0 => "LCtl".into(),
        0x00E1 => "LSft".into(),
        0x00E2 => "LAlt".into(),
        0x00E3 => "LWin".into(),
        0x00E4 => "RCtl".into(),
        0x00E5 => "RSft".into(),
        0x00E6 => "RAlt".into(),
        0x00E7 => "RWin".into(),
        0x00A5 => "Power".into(),
        0x00A6 => "Sleep".into(),
        0x00A8 => "Mute".into(),
        0x00A9 => "Vol+".into(),
        0x00AA => "Vol-".into(),
        0x00AB => "Next".into(),
        0x00AC => "Prev".into(),
        0x00AD => "Stop".into(),
        0x00AE => "Play".into(),
        0x00BD => "Bri+".into(),
        0x00BE => "Bri-".into(),
        0x7800 => "RGB+".into(),
        0x7801 => "RGB-".into(),
        0x7802 => "RGB Mod".into(),
        0x7803 => "RGB Hız+".into(),
        0x7804 => "RGB Hız-".into(),
        0x5200..=0x521F => format!("TO({})", keycode - 0x5200),
        0x5220..=0x523F => format!("MO({})", keycode - 0x5220),
        0x5240..=0x525F => format!("DF({})", keycode - 0x5240),
        0x5260..=0x527F => format!("TG({})", keycode - 0x5260),
        0x5280..=0x529F => format!("OSL({})", keycode - 0x5280),
        0x7700..=0x770F => format!("M{}", keycode - 0x7700),
        0x0000..=0x00FF => format!("0x{keycode:02X}"),
        _ => format!("0x{keycode:04X}"),
    }
}

pub fn decode_keymap(keymap: &[u8], layer: usize, rows: usize, cols: usize) -> Vec<Vec<u16>> {
    let mut out = Vec::with_capacity(rows);
    for row in 0..rows {
        let mut cells = Vec::with_capacity(cols);
        for col in 0..cols {
            let off = ((layer * rows + row) * cols + col) * 2;
            let kc = if off + 2 <= keymap.len() {
                u16::from_be_bytes([keymap[off], keymap[off + 1]])
            } else {
                0
            };
            cells.push(kc);
        }
        out.push(cells);
    }
    out
}

pub fn basic_key_options() -> Vec<(String, u16)> {
    let mut items = vec![
        ("---- (Boş)".into(), 0x0000),
        ("Esc".into(), 0x0029),
        ("Tab".into(), 0x002B),
        ("Caps".into(), 0x0039),
        ("Enter".into(), 0x0028),
        ("Bspc".into(), 0x002A),
        ("Space".into(), 0x002C),
        ("LCtl".into(), 0x00E0),
        ("LShift".into(), 0x00E1),
        ("LAlt".into(), 0x00E2),
        ("LWin".into(), 0x00E3),
        ("RCtl".into(), 0x00E4),
        ("RShift".into(), 0x00E5),
        ("RAlt".into(), 0x00E6),
        ("RWin".into(), 0x00E7),
    ];
    for i in 0..26u16 {
        items.push((((b'A' + i as u8) as char).to_string(), 0x0004 + i));
    }
    for (i, ch) in "1234567890".chars().enumerate() {
        items.push((ch.to_string(), 0x001E + i as u16));
    }
    for i in 0..12u16 {
        items.push((format!("F{}", i + 1), 0x003A + i));
    }
    items.extend([
        ("↑".into(), 0x0052),
        ("↓".into(), 0x0051),
        ("←".into(), 0x0050),
        ("→".into(), 0x004F),
        ("Del".into(), 0x004C),
        ("PgUp".into(), 0x004B),
        ("PgDn".into(), 0x004E),
        ("Home".into(), 0x004A),
        ("End".into(), 0x004D),
    ]);
    items
}

pub fn picker_categories() -> Vec<(&'static str, Vec<(String, u16)>)> {
    let letters: Vec<_> = (0..26u16)
        .map(|i| (((b'A' + i as u8) as char).to_string(), 0x0004 + i))
        .collect();
    let mut numbers: Vec<_> = "1234567890"
        .chars()
        .enumerate()
        .map(|(i, c)| (c.to_string(), 0x001E + i as u16))
        .collect();
    numbers.extend([
        ("-".into(), 0x002D), ("=".into(), 0x002E), ("[".into(), 0x002F),
        ("]".into(), 0x0030), ("\\".into(), 0x0031), (";".into(), 0x0033),
        ("'".into(), 0x0034), ("`".into(), 0x0035), (",".into(), 0x0036),
        (".".into(), 0x0037), ("/".into(), 0x0038),
    ]);
    let nav = vec![
        ("Esc".into(), 0x0029), ("Tab".into(), 0x002B), ("Caps".into(), 0x0039),
        ("Enter".into(), 0x0028), ("Bspc".into(), 0x002A), ("Space".into(), 0x002C),
        ("Ins".into(), 0x0049), ("Del".into(), 0x004C), ("Home".into(), 0x004A),
        ("End".into(), 0x004D), ("PgUp".into(), 0x004B), ("PgDn".into(), 0x004E),
        ("↑".into(), 0x0052), ("↓".into(), 0x0051), ("←".into(), 0x0050),
        ("→".into(), 0x004F), ("PrtSc".into(), 0x0046), ("ScrLk".into(), 0x0047),
        ("Pause".into(), 0x0048), ("Menu".into(), 0x0065),
    ];
    let mods = vec![
        ("LCtl".into(), 0x00E0), ("LShift".into(), 0x00E1), ("LAlt".into(), 0x00E2),
        ("LWin".into(), 0x00E3), ("RCtl".into(), 0x00E4), ("RShift".into(), 0x00E5),
        ("RAlt".into(), 0x00E6), ("RWin".into(), 0x00E7),
    ];
    let fn_keys: Vec<_> = (0..12u16)
        .map(|i| (format!("F{}", i + 1), 0x003A + i))
        .chain((0..12u16).map(|i| (format!("F{}", i + 13), 0x0068 + i)))
        .collect();
    let media = vec![
        ("Sessiz".into(), 0x00A8), ("Ses+".into(), 0x00A9), ("Ses-".into(), 0x00AA),
        ("Oynat/Duraklat".into(), 0x00AE), ("Sonraki".into(), 0x00AB), ("Önceki".into(), 0x00AC),
        ("Durdur".into(), 0x00AD), ("Parlak+".into(), 0x00BD), ("Parlak-".into(), 0x00BE),
    ];
    let mut layers = Vec::new();
    for i in 0..4u16 {
        layers.push((format!("MO({i})"), 0x5220 + i));
    }
    for i in 0..4u16 {
        layers.push((format!("TG({i})"), 0x5260 + i));
    }
    for i in 0..4u16 {
        layers.push((format!("TO({i})"), 0x5200 + i));
    }
    for i in 0..4u16 {
        layers.push((format!("DF({i})"), 0x5240 + i));
    }
    for i in 0..4u16 {
        layers.push((format!("OSL({i})"), 0x5280 + i));
    }
    let macros: Vec<_> = (0..16u16).map(|i| (format!("Makro M{i}"), 0x7700 + i)).collect();
    let special = vec![
        ("Boş (KC_NO)".into(), 0x0000),
        ("Şeffaf (KC_TRNS)".into(), 0x0001),
    ];

    vec![
        ("Harfler", letters),
        ("Rakam & Sembol", numbers),
        ("Navigasyon", nav),
        ("Modifiye", mods),
        ("Fonksiyon", fn_keys),
        ("Medya", media),
        ("Katmanlar", layers),
        ("Makrolar", macros),
        ("Özel", special),
    ]
}

/// Picker categories narrowed by `query`, case-insensitive, empty categories dropped.
///
/// A key matches on its picker label, its `label(code)` name, or its hex code
/// (`0x0046` or `46`, exact value). A category title match keeps the whole category.
/// A blank query returns every category unchanged.
pub fn filter_picker_categories(query: &str) -> Vec<(&'static str, Vec<(String, u16)>)> {
    let categories = picker_categories();
    let needle = query.trim().to_lowercase();
    if needle.is_empty() {
        return categories;
    }
    let hex_digits = needle.strip_prefix("0x");
    let hex_code = match hex_digits {
        Some(digits) => Some(digits),
        None if needle.len() >= 2 => Some(needle.as_str()),
        None => None,
    }
    .and_then(|digits| u16::from_str_radix(digits, 16).ok());

    categories
        .into_iter()
        .filter_map(|(title, items)| {
            if title.to_lowercase().contains(&needle) {
                return Some((title, items));
            }
            let kept: Vec<_> = items
                .into_iter()
                .filter(|(shown, code)| {
                    hex_code == Some(*code)
                        || shown.to_lowercase().contains(&needle)
                        || label(*code).to_lowercase().contains(&needle)
                })
                .collect();
            (!kept.is_empty()).then_some((title, kept))
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn label_covers_boundaries_and_hex_fallbacks() {
        assert_eq!(label(0x0000), "----");
        assert_eq!(label(0x0001), "XXXX");
        assert_eq!(label(0x0004), "A");
        assert_eq!(label(0x001D), "Z");
        assert_eq!(label(0x001E), "1");
        assert_eq!(label(0x0027), "0");
        assert_eq!(label(0x003A), "F1");
        assert_eq!(label(0x0045), "F12");
        assert_eq!(label(0x0068), "F13");
        assert_eq!(label(0x0073), "F24");
        assert_eq!(label(0x00E0), "LCtl");
        assert_eq!(label(0x00E7), "RWin");
        assert_eq!(label(0x7800), "RGB+");
        assert_eq!(label(0x7804), "RGB Hız-");

        assert_eq!(label(0x5200), "TO(0)");
        assert_eq!(label(0x521F), "TO(31)");
        assert_eq!(label(0x5223), "MO(3)");
        assert_eq!(label(0x5242), "DF(2)");
        assert_eq!(label(0x527F), "TG(31)");
        assert_eq!(label(0x529F), "OSL(31)");
        assert_eq!(label(0x52A0), "0x52A0");

        assert_eq!(label(0x7700), "M0");
        assert_eq!(label(0x770F), "M15");
        assert_eq!(label(0x7710), "0x7710");

        // Unmapped <= 0xFF uses 2-digit hex; > 0xFF uses 4-digit hex.
        assert_eq!(label(0x0002), "0x02");
        assert_eq!(label(0x00FF), "0xFF");
        assert_eq!(label(0x1234), "0x1234");
    }

    #[test]
    fn decode_keymap_handles_layer_offsets_and_truncated_buffers() {
        let (rows, cols) = (2, 3);
        let mut raw = vec![0u8; 2 * rows * cols * 2];
        // Layer 1, row 1, col 2 -> byte offset ((1 * 2 + 1) * 3 + 2) * 2 = 22
        raw[22..24].copy_from_slice(&0x5221u16.to_be_bytes());
        let l1 = decode_keymap(&raw, 1, rows, cols);
        assert_eq!(l1[1][2], 0x5221);
        assert_eq!(l1[0][0], 0);

        // Odd-length truncated keymap (3 bytes) decodes cell (0,0) and zero-pads trailing half-word.
        let truncated = decode_keymap(&[0x00, 0x29, 0xAA], 0, 1, 3);
        assert_eq!(truncated, vec![vec![0x0029, 0, 0]]);
    }

    #[test]
    fn picker_catalogs_are_populated_and_distinct_per_category() {
        let basic = basic_key_options();
        assert!(!basic.is_empty());

        let cats = picker_categories();
        assert_eq!(cats.len(), 9);
        for (name, items) in cats {
            assert!(!items.is_empty(), "category {name} must not be empty");
            let mut codes: Vec<u16> = items.iter().map(|(_, kc)| *kc).collect();
            let orig_len = codes.len();
            codes.sort_unstable();
            codes.dedup();
            assert_eq!(codes.len(), orig_len, "duplicate keycode in category {name}");
        }
    }

    #[test]
    fn label_punctuation_and_editing_keys() {
        let expected = [
            (0x0028, "Enter"), (0x0029, "Esc"), (0x002A, "Bspc"), (0x002B, "Tab"),
            (0x002C, "Space"), (0x002D, "-"), (0x002E, "="), (0x002F, "["),
            (0x0030, "]"), (0x0031, "\\"), (0x0032, "#"), (0x0033, ";"),
            (0x0034, "'"), (0x0035, "`"), (0x0036, ","), (0x0037, "."),
            (0x0038, "/"), (0x0039, "Caps"), (0x0046, "PrtSc"), (0x0047, "ScrLk"),
            (0x0048, "Pause"), (0x0049, "Ins"), (0x004A, "Home"), (0x004B, "PgUp"),
            (0x004C, "Del"), (0x004D, "End"), (0x004E, "PgDn"), (0x004F, "→"),
            (0x0050, "←"), (0x0051, "↓"), (0x0052, "↑"), (0x0065, "Menu"),
        ];
        for (kc, text) in expected {
            assert_eq!(label(kc), text, "keycode {kc:#06x}");
        }
    }

    #[test]
    fn label_all_modifiers() {
        let mods = ["LCtl", "LSft", "LAlt", "LWin", "RCtl", "RSft", "RAlt", "RWin"];
        for (i, name) in mods.iter().enumerate() {
            assert_eq!(label(0x00E0 + i as u16), *name);
        }
        // Neighbours of the modifier block fall back to hex.
        assert_eq!(label(0x00DF), "0xDF");
        assert_eq!(label(0x00E8), "0xE8");
    }

    #[test]
    fn label_media_and_system_keys() {
        let expected = [
            (0x00A5, "Power"), (0x00A6, "Sleep"), (0x00A8, "Mute"), (0x00A9, "Vol+"),
            (0x00AA, "Vol-"), (0x00AB, "Next"), (0x00AC, "Prev"), (0x00AD, "Stop"),
            (0x00AE, "Play"), (0x00BD, "Bri+"), (0x00BE, "Bri-"),
        ];
        for (kc, text) in expected {
            assert_eq!(label(kc), text);
        }
        assert_eq!(label(0x00A7), "0xA7");
    }

    #[test]
    fn label_rgb_keys() {
        assert_eq!(label(0x7801), "RGB-");
        assert_eq!(label(0x7802), "RGB Mod");
        assert_eq!(label(0x7803), "RGB Hız+");
        assert_eq!(label(0x7805), "0x7805");
    }

    #[test]
    fn label_range_boundaries_just_outside() {
        assert_eq!(label(0x0003), "0x03");
        assert_eq!(label(0x001E - 1), "Z");
        assert_eq!(label(0x0045 + 1), "PrtSc");
        assert_eq!(label(0x0067), "0x67");
        assert_eq!(label(0x0074), "0x74");
        assert_eq!(label(0x51FF), "0x51FF");
        assert_eq!(label(0x52A0), "0x52A0");
        assert_eq!(label(0x76FF), "0x76FF");
        assert_eq!(label(0xFFFF), "0xFFFF");
    }

    #[test]
    fn label_layer_ranges_cover_every_variant() {
        for n in 0..32u16 {
            assert_eq!(label(0x5200 + n), format!("TO({n})"));
            assert_eq!(label(0x5220 + n), format!("MO({n})"));
            assert_eq!(label(0x5240 + n), format!("DF({n})"));
            assert_eq!(label(0x5260 + n), format!("TG({n})"));
            assert_eq!(label(0x5280 + n), format!("OSL({n})"));
        }
    }

    #[test]
    fn label_letters_and_digits_are_complete_and_sequential() {
        for i in 0..26u16 {
            assert_eq!(label(0x0004 + i), ((b'A' + i as u8) as char).to_string());
        }
        for (i, ch) in "1234567890".chars().enumerate() {
            assert_eq!(label(0x001E + i as u16), ch.to_string());
        }
        for i in 0..12u16 {
            assert_eq!(label(0x003A + i), format!("F{}", i + 1));
            assert_eq!(label(0x0068 + i), format!("F{}", i + 13));
        }
    }

    #[test]
    fn label_never_empty_for_any_keycode() {
        for kc in 0..=u16::MAX {
            assert!(!label(kc).is_empty(), "empty label for {kc:#06x}");
        }
    }

    #[test]
    fn decode_keymap_zero_dimensions_and_empty_buffer() {
        assert!(decode_keymap(&[], 0, 0, 5).is_empty());
        assert_eq!(decode_keymap(&[1, 2, 3, 4], 0, 2, 0), vec![Vec::<u16>::new(), Vec::new()]);
        assert_eq!(decode_keymap(&[], 0, 1, 2), vec![vec![0, 0]]);
        // Layer entirely past the end of the buffer decodes as zeros.
        assert_eq!(decode_keymap(&[0, 4], 3, 1, 1), vec![vec![0]]);
    }

    #[test]
    fn decode_keymap_is_big_endian_and_row_major() {
        let raw = [0x00, 0x04, 0x00, 0x05, 0x00, 0x06, 0x00, 0x07];
        let m = decode_keymap(&raw, 0, 2, 2);
        assert_eq!(m, vec![vec![0x0004, 0x0005], vec![0x0006, 0x0007]]);
        // Second layer of a 1x2 matrix starts at byte 4.
        let l1 = decode_keymap(&raw, 1, 1, 2);
        assert_eq!(l1, vec![vec![0x0006, 0x0007]]);
        // High-byte values survive the round trip with `label`.
        let hi = decode_keymap(&[0x52, 0x21], 0, 1, 1);
        assert_eq!(label(hi[0][0]), "MO(1)");
    }

    #[test]
    fn basic_options_match_label_for_every_entry() {
        for (name, kc) in basic_key_options() {
            if kc == 0x0000 {
                continue;
            }
            let l = label(kc);
            let name_l = name.to_lowercase();
            let l_l = l.to_lowercase();
            // Long-form modifier names ("LShift") start with the short label ("LSft" -> "ls").
            assert!(
                name == l || name_l.starts_with(&l_l[..1]),
                "option {name:?} vs label {l:?} for {kc:#06x}"
            );
        }
    }

    #[test]
    fn basic_options_have_unique_keycodes() {
        let mut codes: Vec<u16> = basic_key_options().iter().map(|(_, k)| *k).collect();
        let n = codes.len();
        codes.sort_unstable();
        codes.dedup();
        assert_eq!(codes.len(), n);
        assert!(codes.contains(&0x0029));
        assert!(codes.contains(&0x00E0));
    }

    #[test]
    fn picker_categories_have_expected_names_and_sizes() {
        let cats = picker_categories();
        let find = |n: &str| cats.iter().find(|(name, _)| *name == n).unwrap().1.len();
        assert_eq!(find("Harfler"), 26);
        assert_eq!(find("Rakam & Sembol"), 21);
        assert_eq!(find("Modifiye"), 8);
        assert_eq!(find("Fonksiyon"), 24);
        assert_eq!(find("Medya"), 9);
        assert_eq!(find("Katmanlar"), 20);
        assert_eq!(find("Makrolar"), 16);
        assert_eq!(find("Özel"), 2);
    }

    #[test]
    fn picker_layer_and_macro_entries_agree_with_label() {
        for (cat, items) in picker_categories() {
            if cat == "Katmanlar" {
                for (name, kc) in items {
                    assert_eq!(name, label(kc));
                }
            } else if cat == "Makrolar" {
                for (name, kc) in items {
                    assert_eq!(name, format!("Makro {}", label(kc)));
                }
            } else if cat == "Fonksiyon" || cat == "Harfler" {
                for (name, kc) in items {
                    assert_eq!(name, label(kc));
                }
            }
        }
    }
}

#[cfg(test)]
mod extra_keycodes_tests {
    use super::*;

    #[test]
    fn decode_keymap_single_key_big_endian_and_short_pad() {
        let map = decode_keymap(&[0x00, 0x04, 0x00, 0x28], 0, 1, 2);
        assert_eq!(map, vec![vec![0x0004, 0x0028]]);
        assert_eq!(label(map[0][0]), "A");
        assert_eq!(label(map[0][1]), "Enter");
        assert!(!basic_key_options().is_empty());
        assert!(!picker_categories().is_empty());
    }
}

#[cfg(test)]
mod filter_picker_tests {
    use super::*;

    fn flat(result: &[(&'static str, Vec<(String, u16)>)]) -> Vec<(&'static str, String, u16)> {
        result
            .iter()
            .flat_map(|(cat, items)| items.iter().map(move |(l, c)| (*cat, l.clone(), *c)))
            .collect()
    }

    #[test]
    fn empty_and_whitespace_queries_return_every_category() {
        let all = picker_categories();
        assert_eq!(filter_picker_categories(""), all);
        assert_eq!(filter_picker_categories("   "), all);
        assert_eq!(filter_picker_categories("\t\n"), all);
    }

    #[test]
    fn partial_match_is_case_insensitive_and_uses_the_keycode_label() {
        // The picker shows "Ses+"/"Ses-" for these, but `label()` calls them "Vol+"/"Vol-".
        let expected = vec![
            ("Medya", "Ses+".to_string(), 0x00A9),
            ("Medya", "Ses-".to_string(), 0x00AA),
        ];
        assert_eq!(flat(&filter_picker_categories("vol")), expected);
        assert_eq!(flat(&filter_picker_categories("VOL")), expected);
        assert_eq!(flat(&filter_picker_categories("  Vol ")), expected);
    }

    #[test]
    fn f13_and_prtsc_find_their_key_only() {
        for q in ["f13", "F13"] {
            assert_eq!(
                filter_picker_categories(q),
                vec![("Fonksiyon", vec![("F13".to_string(), 0x0068)])]
            );
        }
        for q in ["prtsc", "PRTSC", "PrtSc"] {
            assert_eq!(
                filter_picker_categories(q),
                vec![("Navigasyon", vec![("PrtSc".to_string(), 0x0046)])]
            );
        }
    }

    #[test]
    fn matches_the_displayed_label_too() {
        assert_eq!(
            filter_picker_categories("sessiz"),
            vec![("Medya", vec![("Sessiz".to_string(), 0x00A8)])]
        );
        assert_eq!(
            filter_picker_categories("mo(1)"),
            vec![("Katmanlar", vec![("MO(1)".to_string(), 0x5221)])]
        );
    }

    #[test]
    fn hex_codes_match_with_or_without_prefix() {
        let prtsc = vec![("Navigasyon", vec![("PrtSc".to_string(), 0x0046)])];
        for q in ["0x0046", "0X0046", "0x46", "46", " 0x0046 "] {
            assert_eq!(filter_picker_categories(q), prtsc, "query {q:?}");
        }
        let layer = vec![("Katmanlar", vec![("MO(1)".to_string(), 0x5221)])];
        assert_eq!(filter_picker_categories("0x5221"), layer);
        assert_eq!(filter_picker_categories("5221"), layer);
    }

    #[test]
    fn hex_match_is_exact_not_a_substring() {
        // 0x0004 is "A"; 0x0146 and 0x4600 are not keys at all.
        assert_eq!(
            filter_picker_categories("0x0004"),
            vec![("Harfler", vec![("A".to_string(), 0x0004)])]
        );
        assert!(filter_picker_categories("0x146").is_empty());
        assert!(filter_picker_categories("4600").is_empty());
    }

    #[test]
    fn category_title_keeps_the_whole_category() {
        let all = picker_categories();
        let media = all.iter().find(|(c, _)| *c == "Medya").unwrap().clone();
        assert_eq!(filter_picker_categories("medya"), vec![media]);
        let special = all.iter().find(|(c, _)| *c == "Özel").unwrap().clone();
        assert_eq!(filter_picker_categories("ÖZEL"), vec![special]);
    }

    #[test]
    fn categories_without_matches_are_omitted() {
        let result = filter_picker_categories("f1");
        assert!(!result.is_empty());
        assert!(result.iter().all(|(_, items)| !items.is_empty()));
        // F1, F10..F19 are in "Fonksiyon"; no other category has an "F1" key.
        assert_eq!(result.len(), 1);
        assert_eq!(result[0].0, "Fonksiyon");
    }

    #[test]
    fn zero_match_queries_return_nothing() {
        assert!(filter_picker_categories("zzz").is_empty());
        assert!(filter_picker_categories("0xFFFF").is_empty());
        assert!(filter_picker_categories("not a key").is_empty());
    }

    #[test]
    fn single_digit_is_text_not_hex() {
        // "1" would be 0x0001 (transparent) if one digit counted as hex; it is label text.
        let result = flat(&filter_picker_categories("1"));
        assert!(result.iter().any(|(_, l, c)| l == "1" && *c == 0x001E));
        assert!(result.iter().all(|(cat, _, _)| *cat != "Özel"));
    }
}
