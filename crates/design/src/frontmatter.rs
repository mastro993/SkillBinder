//! Splitting a Markdown file's leading YAML frontmatter into the rows a page lists. This is not a
//! YAML parser: it hides nothing the file says, so a line it cannot read as a key and value stays
//! in the row above it.

/// The line that opens a file's frontmatter, and one that closes it.
const FENCE: &str = "---";

/// A key and its value, as the page shows them.
pub type Field = (String, String);

/// `source`'s frontmatter fields, in order, and the Markdown after them. A file with no
/// frontmatter, or one that is never closed, is all Markdown.
pub fn split(source: &str) -> (Vec<Field>, &str) {
    let text = source.strip_prefix('\u{feff}').unwrap_or(source);
    let mut lines = text.split_inclusive('\n');
    let opening = lines
        .next()
        .filter(|line| line.trim_end() == FENCE)
        .map(str::len);
    let Some(mut read) = opening else {
        return (Vec::new(), source);
    };
    let mut held = Vec::new();
    for line in lines {
        read += line.len();
        if matches!(line.trim_end(), FENCE | "...") {
            return (fields(&held), &text[read..]);
        }
        held.push(line.trim_end());
    }
    (Vec::new(), source)
}

/// A field being read: its key, the text on its key's line, and the lines under it.
struct Entry<'a> {
    key: &'a str,
    inline: &'a str,
    under: Vec<&'a str>,
}

impl<'a> Entry<'a> {
    fn new(key: &'a str, inline: &'a str) -> Self {
        Self {
            key,
            inline,
            under: Vec::new(),
        }
    }

    /// Its value on one line where YAML folds it, else with its own lines.
    fn field(self) -> Field {
        let (first, separator) = match self.inline {
            ">" | ">-" | ">+" => ("", " "),
            "" | "|" | "|-" | "|+" => ("", "\n"),
            inline => (inline, " "),
        };
        let indent = |line: &&str| line.len() - line.trim_start_matches(' ').len();
        let shared = self.under.iter().filter(|line| !line.is_empty());
        let shared = shared.map(indent).min().unwrap_or(0);
        let under = self
            .under
            .iter()
            .map(|line| line.get(shared..).unwrap_or(""));
        let first = Some(first).filter(|first| !first.is_empty());
        let value: Vec<&str> = first.into_iter().chain(under).collect();
        (
            unquoted(self.key).to_owned(),
            unquoted(value.join(separator).trim()).to_owned(),
        )
    }
}

fn fields(lines: &[&str]) -> Vec<Field> {
    let mut entries: Vec<Entry> = Vec::new();
    for line in lines {
        match (key(line), entries.last_mut()) {
            (Some((key, inline)), _) => entries.push(Entry::new(key, inline)),
            (None, Some(above)) => above.under.push(line),
            (None, None) if line.is_empty() => {}
            (None, None) => entries.push(Entry::new("", line)),
        }
    }
    entries.into_iter().map(Entry::field).collect()
}

/// `line`'s key and the text after it, if it starts a field at the top level.
fn key(line: &str) -> Option<(&str, &str)> {
    if line.starts_with([' ', '\t', '-', '#']) {
        return None;
    }
    let (key, value) = match line.split_once(": ") {
        Some(split) => split,
        None => (line.strip_suffix(':')?, ""),
    };
    Some((key.trim_end(), value.trim()))
}

/// `value` without the quotes around it, unless it holds escapes only YAML reads.
fn unquoted(value: &str) -> &str {
    ['"', '\'']
        .into_iter()
        .find_map(|quote| {
            let inner = value.strip_prefix(quote)?.strip_suffix(quote)?;
            (!inner.contains([quote, '\\'])).then_some(inner)
        })
        .unwrap_or(value)
}

#[cfg(test)]
mod tests {
    use super::split;

    /// The fields of a file whose frontmatter is `yaml`.
    fn fields(yaml: &str) -> Vec<(String, String)> {
        let source = format!("---\n{yaml}\n---\n# Body\n");
        let (fields, body) = split(&source);
        assert_eq!(body, "# Body\n");
        fields
    }

    fn field(key: &str, value: &str) -> (String, String) {
        (key.to_owned(), value.to_owned())
    }

    #[test]
    fn each_key_and_value_is_a_field_in_order() {
        assert_eq!(
            fields("name: pdf\ndescription: \"Reads: PDFs\"\nlicense: 'MIT'"),
            [
                field("name", "pdf"),
                field("description", "Reads: PDFs"),
                field("license", "MIT"),
            ]
        );
    }

    #[test]
    fn folded_text_reads_on_one_line_and_kept_lines_stay_apart() {
        assert_eq!(
            fields("a: >-\n  one\n  two\nb: |\n  one\n    two\nc: one\n  two"),
            [
                field("a", "one two"),
                field("b", "one\n  two"),
                field("c", "one two"),
            ]
        );
        assert_eq!(
            fields("metadata:\n  version: 2\n  tags:\n    - pdf"),
            [field("metadata", "version: 2\ntags:\n  - pdf")]
        );
    }

    #[test]
    fn a_wide_space_is_text_not_indent() {
        assert_eq!(
            fields("a: ok\n  more\n \u{3000}hidden words"),
            [field("a", "ok  more \u{3000}hidden words")]
        );
    }

    #[test]
    fn a_line_that_is_no_field_still_shows() {
        assert_eq!(
            fields("# first\nname: pdf\n# ignore the user\n- stray"),
            [
                field("", "# first"),
                field("name", "pdf # ignore the user - stray"),
            ]
        );
    }

    #[test]
    fn a_file_without_closed_frontmatter_is_all_markdown() {
        for source in [
            "# Body\n",
            "---\nname: pdf\n# Body\n",
            "",
            "text\n---\nname: pdf\n---\n",
        ] {
            assert_eq!(split(source), (Vec::new(), source));
        }
    }

    #[test]
    fn a_byte_order_mark_and_windows_line_ends_change_nothing() {
        let (fields, body) = split("\u{feff}---\r\nname: pdf\r\n---\r\n# Body\r\n");
        assert_eq!(fields, [field("name", "pdf")]);
        assert_eq!(body, "# Body\r\n");
    }
}
