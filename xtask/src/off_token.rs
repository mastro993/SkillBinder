//! The off-token ratchet: raw size, color, and alpha literals in `crates/ui` outside tests.
//!
//! Rune takes sizes and alphas as bare `f32` arguments and colors from `rune::hex` or `Color`
//! constructors (ADR 0045), so the ratchet counts every float literal other than `0.0` and `1.0`,
//! every `hex(`, `rgb(`, and `rgba(` call, and every numeric `f32`/`f64` constant, which would
//! otherwise hide a literal behind a name. Each is debt: sizes, colors, and alphas come from the
//! design-system tokens. `xtask verify` fails unless the count equals the checked-in baseline, so the
//! baseline drops with the literals: `cargo run -p xtask -- off-token` lowers it after a change
//! removes some.
use anyhow::{Context, bail, ensure};
use std::{fs, path::Path};

const CRATE_ROOT: &str = "crates/ui/src/lib.rs";
const BASELINE: &str = "xtask/off-token-baseline.txt";
const BASELINE_HEADER: &str = "\
# Float literals other than 0.0 and 1.0, hex(, rgb(, and rgba( calls, and numeric f32/f64
# constants, in crates/ui/src outside tests, which `cargo run -p xtask -- verify` counts. The
# count may only go down: take values from crates/design's tokens, then run
# `cargo run -p xtask -- off-token`.
";

/// What a literal sets.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug)]
enum Kind {
    Float,
    Color,
    Constant,
}

/// Fails unless `crates/ui` has exactly as many literals as the baseline records, so a change
/// that removes literals lowers the baseline in the same commit and leaves no slack behind.
pub fn verify(root: &Path) -> anyhow::Result<()> {
    let count = count(root)?.len();
    let baseline = baseline(root)?;
    ensure!(
        count <= baseline,
        "crates/ui has {count} off-token literals, more than the {baseline} in {BASELINE}; take the new values from crates/design's tokens (`cargo run -p xtask -- off-token` lists every literal)"
    );
    ensure!(
        count == baseline,
        "crates/ui has {count} off-token literals, below the baseline of {baseline} in {BASELINE}; run `cargo run -p xtask -- off-token` to lower it"
    );
    Ok(())
}

/// Lists every literal, and lowers the baseline to the count; it never raises it.
pub fn lower(root: &Path) -> anyhow::Result<()> {
    let found = count(root)?;
    for (file, line, kind) in &found {
        println!("{file}:{line}: {kind:?}");
    }
    let baseline = baseline(root)?;
    let count = found.len();
    if count > baseline {
        bail!("{count} literals is above the baseline of {baseline}; remove the new ones instead");
    }
    let path = root.join(BASELINE);
    fs::write(&path, format!("{BASELINE_HEADER}{count}\n"))
        .with_context(|| format!("Could not write {}", path.display()))?;
    println!("Baseline {baseline} → {count}.");
    Ok(())
}

fn baseline(root: &Path) -> anyhow::Result<usize> {
    let path = root.join(BASELINE);
    let text = fs::read_to_string(&path)
        .with_context(|| format!("Missing baseline {}", path.display()))?;
    text.lines()
        .find(|line| !line.starts_with('#') && !line.trim().is_empty())
        .and_then(|line| line.trim().parse().ok())
        .with_context(|| format!("{} must hold one count", path.display()))
}

/// Every literal as (file, line, kind), following `mod` declarations from the crate root and
/// skipping `#[cfg(test)]` items, so test modules in their own files are skipped too.
fn count(root: &Path) -> anyhow::Result<Vec<(String, usize, Kind)>> {
    let mut found = Vec::new();
    let mut pending = vec![root.join(CRATE_ROOT)];
    while let Some(path) = pending.pop() {
        let text = fs::read_to_string(&path)
            .with_context(|| format!("Could not read {}", path.display()))?;
        let relative = path
            .strip_prefix(root)
            .unwrap_or(&path)
            .display()
            .to_string();
        let dir = match path.file_stem().and_then(|stem| stem.to_str()) {
            Some("lib" | "main") => path.parent().map(Path::to_path_buf),
            _ => path
                .parent()
                .zip(path.file_stem())
                .map(|(dir, stem)| dir.join(stem)),
        }
        .context("Module path has no directory")?;
        let lines: Vec<&str> = text.lines().collect();
        let mut index = 0;
        while let Some(line) = lines.get(index) {
            let code = code(line);
            if code.trim() == "#[cfg(test)]" {
                index = item_end(&lines, index + 1);
                continue;
            }
            if let Some(name) = module(code) {
                pending.push(dir.join(format!("{name}.rs")));
            }
            if numeric_constant(code) {
                found.push((relative.clone(), index + 1, Kind::Constant));
            } else {
                for kind in literals(code) {
                    found.push((relative.clone(), index + 1, kind));
                }
            }
            index += 1;
        }
    }
    found.sort();
    Ok(found)
}

/// The line before any `//` comment that is not inside a string.
fn code(line: &str) -> &str {
    let mut in_string = false;
    let mut previous = ' ';
    for (at, char) in line.char_indices() {
        match char {
            '"' if previous != '\\' => in_string = !in_string,
            '/' if previous == '/' && !in_string => return &line[..at - 1],
            _ => {}
        }
        previous = char;
    }
    line
}

/// The index after the item starting at `start`: through its braces, or its `;`.
fn item_end(lines: &[&str], start: usize) -> usize {
    let (mut depth, mut opened) = (0usize, false);
    for (index, line) in lines.iter().enumerate().skip(start) {
        let code = code(line);
        if code.trim_start().starts_with("#[") {
            continue;
        }
        for char in code.chars() {
            match char {
                '{' => (depth, opened) = (depth + 1, true),
                '}' => depth = depth.saturating_sub(1),
                _ => {}
            }
        }
        if depth == 0 && (opened || code.trim_end().ends_with(';')) {
            return index + 1;
        }
    }
    lines.len()
}

/// The name in `mod name;`, with any visibility.
fn module(code: &str) -> Option<&str> {
    let code = code.trim();
    let code = match code.strip_prefix("pub") {
        Some(rest) if rest.starts_with('(') => rest.split_once(')')?.1.trim_start(),
        Some(rest) => rest.trim_start(),
        None => code,
    };
    code.strip_prefix("mod ")?.strip_suffix(';').map(str::trim)
}

/// Whether `code` declares an `f32` or `f64` constant holding a bare number, such as
/// `pub(super) const GAP: f32 = 6.;`.
fn numeric_constant(code: &str) -> bool {
    let Some((head, value)) = code.split_once('=') else {
        return false;
    };
    let head = head.trim_end();
    let declares = head.split_whitespace().any(|word| word == "const")
        && (head.ends_with(": f32") || head.ends_with(": f64"));
    let value = value.trim().strip_suffix(';').unwrap_or(value.trim());
    declares && number_then_paren(&format!("{value})")).is_some()
}

fn literals(code: &str) -> Vec<Kind> {
    let code = blank_strings(code);
    let mut kinds = Vec::new();
    for call in ["hex(", "rgb(", "rgba("] {
        for (at, _) in code.match_indices(call) {
            let starts_word = !code[..at]
                .chars()
                .next_back()
                .is_some_and(|c| c.is_alphanumeric() || c == '_');
            if starts_word {
                kinds.push(Kind::Color);
            }
        }
    }
    let bytes = code.as_bytes();
    let word_byte = |at: usize| bytes[at].is_ascii_alphanumeric() || bytes[at] == b'_';
    let digits = |mut at: usize| {
        while at < bytes.len() && (bytes[at].is_ascii_digit() || bytes[at] == b'_') {
            at += 1;
        }
        at
    };
    let mut at = 0;
    while at < bytes.len() {
        if !bytes[at].is_ascii_digit() {
            at += 1;
            continue;
        }
        let start = at;
        let inside_word = start > 0 && word_byte(start - 1);
        let field =
            start > 0 && bytes[start - 1] == b'.' && !(start > 1 && bytes[start - 2] == b'.');
        at = digits(at);
        let mut float = false;
        let next = bytes.get(at + 1).copied();
        if bytes.get(at) == Some(&b'.')
            && next != Some(b'.')
            && !next.is_some_and(|b| b.is_ascii_alphabetic() || b == b'_')
        {
            float = true;
            at = digits(at + 1);
        }
        let number = code[start..at].replace('_', "");
        let suffix = ["f32", "f64"]
            .into_iter()
            .find(|suffix| code[at..].starts_with(suffix));
        if let Some(suffix) = suffix {
            float = true;
            at += suffix.len();
        }
        let neutral = number
            .trim_end_matches('.')
            .parse::<f64>()
            .is_ok_and(|value| value == 0.0 || value == 1.0);
        if float && !inside_word && !field && !neutral {
            kinds.push(Kind::Float);
        }
        while inside_word && at < bytes.len() && word_byte(at) {
            at += 1;
        }
    }
    kinds
}

/// `code` with the inside of its string literals blanked. Inside a string a backslash escapes
/// exactly the next char; outside one a char literal such as `'"'` is skipped whole, while a
/// lifetime such as `'a` stays code. Raw strings are not handled.
fn blank_strings(code: &str) -> String {
    let chars: Vec<char> = code.chars().collect();
    let mut blanked = String::with_capacity(code.len());
    let mut in_string = false;
    let mut at = 0;
    while at < chars.len() {
        let char = chars[at];
        if in_string {
            match char {
                '\\' => {
                    blanked.push(' ');
                    if at + 1 < chars.len() {
                        blanked.push(' ');
                    }
                    at += 2;
                    continue;
                }
                '"' => {
                    in_string = false;
                    blanked.push(char);
                }
                _ => blanked.push(' '),
            }
        } else if char == '"' {
            in_string = true;
            blanked.push(char);
        } else if let Some(end) = (char == '\'')
            .then(|| char_literal_end(&chars, at))
            .flatten()
        {
            blanked.extend(&chars[at..=end]);
            at = end;
        } else {
            blanked.push(char);
        }
        at += 1;
    }
    blanked
}

/// Where the char literal opening at `chars[at]` (a `'`) ends, or `None` for a lifetime.
fn char_literal_end(chars: &[char], at: usize) -> Option<usize> {
    match chars.get(at + 1)? {
        '\\' => (at + 3..chars.len()).find(|&end| chars[end] == '\''),
        '\'' => None,
        _ => (chars.get(at + 2) == Some(&'\'')).then_some(at + 2),
    }
}

/// The numeric literal, such as `-3.`, `0.5`, or `12f32`, that `rest` starts with, when a `)`
/// follows it.
fn number_then_paren(rest: &str) -> Option<f64> {
    let rest = rest.trim_start();
    let (sign, digits) = match rest.strip_prefix('-') {
        Some(digits) => (-1., digits),
        None => (1., rest),
    };
    if !digits.starts_with(|c: char| c.is_ascii_digit()) {
        return None;
    }
    let end = digits
        .find(|c: char| !(c.is_ascii_digit() || c == '.' || c == '_'))
        .unwrap_or(digits.len());
    let (number, rest) = digits.split_at(end);
    let rest = rest
        .strip_prefix("f32")
        .or_else(|| rest.strip_prefix("f64"))
        .unwrap_or(rest);
    let value: f64 = number.replace('_', "").parse().ok()?;
    rest.trim_start().starts_with(')').then_some(sign * value)
}

#[cfg(test)]
mod tests {
    use super::{Kind, code, item_end, literals, module, numeric_constant};

    #[test]
    fn float_literals_and_color_calls_count_and_token_reads_do_not() {
        let kinds = literals(
            ".size(16.0).mt(-3.5).w(ICON).bg(hex(\"#fff\")).c(rgba(1, 2, 3, 4)).alpha(0.5).fill(rgb(0))",
        );
        assert_eq!(
            kinds,
            [
                Kind::Color,
                Kind::Color,
                Kind::Color,
                Kind::Float,
                Kind::Float,
                Kind::Float
            ]
        );
        assert!(literals("let x = size_hex(3);").is_empty());
        assert!(literals("w(HEADER + 2)").is_empty());
    }

    #[test]
    fn neutral_floats_integers_fields_and_strings_do_not_count() {
        assert!(literals(".mt(0.0).alpha(1.0).alpha(0.).a(1f32).b(0_f32)").is_empty());
        assert!(literals("let a = pair.0 + t.1.5; for i in 0..12 {} let n = 12;").is_empty());
        assert!(literals("let s = \"0.5 rgb(1)\";").is_empty());
        assert_eq!(
            literals("x(12f32) y(0x1F) z(2.5)"),
            [Kind::Float, Kind::Float]
        );
    }

    #[test]
    fn an_escaped_backslash_closes_its_string_and_a_quote_char_opens_none() {
        let floats = |code: &str| literals(code).len();
        assert_eq!(floats("x(\"\\\\\", 2.5)"), 1);
        assert_eq!(floats("x('\"', 2.5)"), 1);
        assert_eq!(floats("x('\\'', 2.5)"), 1);
        assert_eq!(floats("x(\"a\\\"b 3.5\", 2.5)"), 1);
        assert_eq!(floats("fn f<'a>(x: &'a str) { y(2.5) }"), 1);
    }

    #[test]
    fn numeric_constants_count_and_derived_ones_do_not() {
        assert!(numeric_constant("const GLYPH: f32 = 13.;"));
        assert!(numeric_constant("pub(super) const DIM: f64 = 0.5;"));
        assert!(!numeric_constant("const GAP: f32 = space::MD;"));
        assert!(!numeric_constant("const HALF: f32 = HEADER / 2.;"));
        assert!(!numeric_constant("const COUNT: usize = 3;"));
        assert!(!numeric_constant("let x: f32 = 3.;"));
    }

    #[test]
    fn comments_are_not_code_but_strings_keep_their_slashes() {
        assert_eq!(code("a(px(1.)) // px(2.)"), "a(px(1.)) ");
        assert_eq!(
            code(r#"let url = "https://x"; // note"#),
            r#"let url = "https://x"; "#
        );
    }

    #[test]
    fn test_items_end_at_their_closing_brace_or_semicolon() {
        let lines = ["mod tests {", "    fn a() {}", "}", "fn after() {}"];
        assert_eq!(item_end(&lines, 0), 3);
        assert_eq!(item_end(&["#[expect(x)]", "mod frames;", "x"], 0), 2);
    }

    #[test]
    fn module_declarations_name_their_file() {
        assert_eq!(module("pub(super) mod menu;"), Some("menu"));
        assert_eq!(module("mod frames;"), Some("frames"));
        assert_eq!(module("mod inline {"), None);
    }
}
