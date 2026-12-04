/// Decode the common HTML character references used by the tokenizer.
/// The full WHATWG named-reference table is a separate conformance milestone.
pub(crate) fn decode(input: &str, in_attribute: bool) -> String {
    let chars: Vec<char> = input.chars().collect();
    let mut output = String::new();
    let mut i = 0;
    while i < chars.len() {
        if chars[i] != '&' { output.push(chars[i]); i += 1; continue; }
        let start = i;
        i += 1;
        if i < chars.len() && chars[i] == '#' {
            i += 1;
            let hex = i < chars.len() && matches!(chars[i], 'x' | 'X');
            if hex { i += 1; }
            let digits_start = i;
            while i < chars.len() && if hex { chars[i].is_ascii_hexdigit() } else { chars[i].is_ascii_digit() } { i += 1; }
            if i == digits_start {
                output.push('&');
                i = start + 1;
                continue;
            }
            let digits: String = chars[digits_start..i].iter().collect();
            let parsed = if hex { u32::from_str_radix(&digits, 16).ok() } else { digits.parse::<u32>().ok() };
            if i < chars.len() && chars[i] == ';' { i += 1; }
            output.push(parsed.and_then(valid_numeric_reference).unwrap_or('\u{fffd}'));
            continue;
        }

        let mut best: Option<(usize, &'static str)> = None;
        for (name, value) in NAMED {
            let name_chars: Vec<char> = name.chars().collect();
            if i + name_chars.len() <= chars.len() && chars[i..i + name_chars.len()] == name_chars {
                let end = i + name_chars.len();
                let has_semicolon = name.ends_with(';');
                if !has_semicolon && in_attribute && end < chars.len() && (chars[end].is_ascii_alphanumeric() || chars[end] == '=') { continue; }
                if best.is_none_or(|(old_end, _)| end > old_end) { best = Some((end, value)); }
            }
        }
        if let Some((end, value)) = best {
            output.push_str(value);
            i = end;
        } else {
            output.push('&');
            i = start + 1;
        }
    }
    output
}

fn valid_numeric_reference(value: u32) -> Option<char> {
    if value == 0 || value > 0x10ffff || (0xd800..=0xdfff).contains(&value) { return None; }
    let mapped = match value {
        0x80 => 0x20ac, 0x82 => 0x201a, 0x83 => 0x0192, 0x84 => 0x201e,
        0x85 => 0x2026, 0x86 => 0x2020, 0x87 => 0x2021, 0x88 => 0x02c6,
        0x89 => 0x2030, 0x8a => 0x0160, 0x8b => 0x2039, 0x8c => 0x0152,
        0x8e => 0x017d, 0x91 => 0x2018, 0x92 => 0x2019, 0x93 => 0x201c,
        0x94 => 0x201d, 0x95 => 0x2022, 0x96 => 0x2013, 0x97 => 0x2014,
        0x98 => 0x02dc, 0x99 => 0x2122, 0x9a => 0x0161, 0x9b => 0x203a,
        0x9c => 0x0153, 0x9e => 0x017e, 0x9f => 0x0178,
        other => other,
    };
    char::from_u32(mapped)
}

// Each entry is (reference spelling, replacement). Entries with no semicolon
// preserve the legacy spellings accepted by HTML in text contexts.
const NAMED: &[(&str, &str)] = &[
    ("amp;", "&"), ("amp", "&"), ("apos;", "'"), ("copy;", "©"), ("copy", "©"),
    ("gt;", ">"), ("gt", ">"), ("hellip;", "…"), ("laquo;", "«"), ("ldquo;", "“"),
    ("lsquo;", "‘"), ("lt;", "<"), ("lt", "<"), ("mdash;", "—"), ("nbsp;", "\u{00a0}"),
    ("nbsp", "\u{00a0}"), ("ndash;", "–"), ("para;", "¶"), ("pound;", "£"),
    ("quot;", "\""), ("quot", "\""), ("raquo;", "»"), ("rdquo;", "”"), ("reg;", "®"),
    ("reg", "®"), ("rsquo;", "’"), ("trade;", "™"), ("yen;", "¥"),
];
