//! kramdown's `$$` math, rewritten so Zola's CommonMark renderer prints what kramdown printed.
//!
//! kramdown turned `$$...$$` into `\(...\)` when it sat inside a paragraph, and into a bare
//! `\[...\]` when it was a whole paragraph of its own; the page then loaded MathJax, which
//! typesets both. CommonMark has no math, so:
//!
//! * inline math becomes `\\(` + TeX + `\\)` with every ASCII punctuation character in the TeX
//!   backslash-escaped: CommonMark turns each escape back into the plain character, so the HTML
//!   carries the TeX exactly, and no `_`, `*` or `\` in it is read as Markdown;
//! * display math becomes `\[` + TeX + `\]` inside a `<div>` HTML block, HTML-escaped like
//!   kramdown did, which CommonMark passes through untouched.
//!
//! Code (fenced blocks, indented blocks, code spans) and HTML blocks are left alone, as
//! kramdown left them.

/// Converts the kramdown math in a Markdown document.
pub fn convert(markdown: &str) -> String {
    map_paragraphs(markdown, |text| {
        if !text.contains("$$") {
            text.to_owned()
        } else if let Some(tex) = display_math(text) {
            format!("<div>\n\\[{}\\]\n</div>\n", escape_html(tex))
        } else {
            inline_math(text)
        }
    })
}

/// kramdown printed a closing tag with no opening tag before it in the paragraph as text, like
/// "right before </body> tag"; CommonMark would pass it to the browser, which hides it.
pub fn escape_stray_closing_tags(markdown: &str) -> String {
    map_paragraphs(markdown, |text| {
        let mut out = String::with_capacity(text.len());
        let mut rest = text;
        while !rest.is_empty() {
            if rest.starts_with('`') {
                let span = code_span_len(rest);
                out.push_str(&rest[..span]);
                rest = &rest[span..];
                continue;
            }
            if let Some(name) = closing_tag_name(rest) {
                let tag_len = rest.find('>').expect("a closing tag ends with >") + 1;
                if opened_before(&out, name) {
                    out.push_str(&rest[..tag_len]);
                } else {
                    out.push_str(&rest[..tag_len].replace('<', "&lt;").replace('>', "&gt;"));
                }
                rest = &rest[tag_len..];
                continue;
            }
            let ch = rest.chars().next().expect("rest is not empty");
            out.push(ch);
            rest = &rest[ch.len_utf8()..];
        }
        out
    })
}

/// `</name>` at the start of `text`.
fn closing_tag_name(text: &str) -> Option<&str> {
    let inner = text.strip_prefix("</")?;
    let name_len = inner.find(|c: char| !c.is_ascii_alphanumeric())?;
    let name = &inner[..name_len];
    let after = inner[name_len..].trim_start();
    (name_len > 0 && name.starts_with(|c: char| c.is_ascii_alphabetic()) && after.starts_with('>')).then_some(name)
}

fn opened_before(text: &str, name: &str) -> bool {
    let lower = text.to_ascii_lowercase();
    let open = format!("<{}", name.to_ascii_lowercase());
    lower
        .match_indices(&open)
        .any(|(i, _)| lower[i + open.len()..].starts_with(|c: char| c == '>' || c == '/' || c.is_whitespace()))
}

/// The length of a code span (or of an unmatched backtick run) at the start of `text`.
fn code_span_len(text: &str) -> usize {
    let run = text.chars().take_while(|c| *c == '`').count();
    find_closing_backticks(&text[run..], run).map_or(run, |end| run + end + run)
}

/// Applies `f` to each paragraph-like block, leaving code (fenced or indented) and HTML blocks
/// as they are.
fn map_paragraphs(markdown: &str, f: impl Fn(&str) -> String) -> String {
    let mut out = String::with_capacity(markdown.len());
    let mut block: Vec<&str> = Vec::new();
    let mut fence: Option<(char, usize)> = None;
    let flush = |out: &mut String, block: &mut Vec<&str>| {
        if block.is_empty() {
            return;
        }
        let text: String = block.concat();
        block.clear();
        if is_html_block(&text) || is_indented_code(&text) {
            out.push_str(&text);
        } else {
            out.push_str(&f(&text));
        }
    };
    for line in markdown.split_inclusive('\n') {
        if let Some((ch, len)) = fence {
            out.push_str(line);
            if closes_fence(line, ch, len) {
                fence = None;
            }
            continue;
        }
        if let Some(opened) = opens_fence(line) {
            flush(&mut out, &mut block);
            out.push_str(line);
            fence = Some(opened);
            continue;
        }
        if line.trim().is_empty() {
            flush(&mut out, &mut block);
            out.push_str(line);
            continue;
        }
        block.push(line);
    }
    flush(&mut out, &mut block);
    out
}

fn opens_fence(line: &str) -> Option<(char, usize)> {
    let trimmed = line.trim_start_matches([' ', '\t']);
    let ch = trimmed.chars().next().filter(|c| *c == '`' || *c == '~')?;
    let len = trimmed.chars().take_while(|c| *c == ch).count();
    (len >= 3).then_some((ch, len))
}

fn closes_fence(line: &str, ch: char, len: usize) -> bool {
    let trimmed = line.trim();
    trimmed.chars().count() >= len && trimmed.chars().all(|c| c == ch)
}

fn is_html_block(text: &str) -> bool {
    const TAGS: &[&str] = &[
        "<div",
        "<figure",
        "<table",
        "<pre",
        "<p>",
        "<p ",
        "<ul",
        "<ol",
        "<script",
        "<style",
        "<blockquote",
        "<iframe",
        "<center",
        "<h1",
        "<h2",
        "<h3",
        "<h4",
        "<h5",
        "<h6",
        "<hr",
        "<!--",
    ];
    let first = text.trim_start_matches(' ');
    TAGS.iter().any(|tag| first.starts_with(tag))
}

fn is_indented_code(text: &str) -> bool {
    text.lines().all(|l| l.starts_with("    ") || l.starts_with('\t'))
}

/// A paragraph that is one `$$...$$` and nothing else (up to three spaces of indent).
fn display_math(text: &str) -> Option<&str> {
    let indent = text.len() - text.trim_start_matches(' ').len();
    if indent > 3 {
        return None;
    }
    let inner = text[indent..].strip_prefix("$$")?;
    let end = inner.find("$$")?;
    inner[end + 2..].trim().is_empty().then(|| inner[..end].trim())
}

/// Replaces each `$$...$$` outside code spans with escaped `\\(...\\)`.
fn inline_math(text: &str) -> String {
    let mut out = String::with_capacity(text.len() + 16);
    let mut rest = text;
    while !rest.is_empty() {
        if rest.starts_with('`') {
            let span = code_span_len(rest);
            out.push_str(&rest[..span]);
            rest = &rest[span..];
            continue;
        }
        if rest.starts_with("\\$") {
            out.push_str("\\$");
            rest = &rest[2..];
            continue;
        }
        if let Some(inner) = rest.strip_prefix("$$")
            && let Some(end) = inner.find("$$")
        {
            out.push_str("\\\\(");
            out.push_str(&escape_markdown(inner[..end].trim()));
            out.push_str("\\\\)");
            rest = &inner[end + 2..];
            continue;
        }
        let ch = rest.chars().next().expect("rest is not empty");
        out.push(ch);
        rest = &rest[ch.len_utf8()..];
    }
    out
}

/// The offset of a backtick run of exactly `run` characters in `text`.
fn find_closing_backticks(text: &str, run: usize) -> Option<usize> {
    let mut offset = 0;
    while let Some(pos) = text[offset..].find('`') {
        let start = offset + pos;
        let len = text[start..].chars().take_while(|c| *c == '`').count();
        if len == run {
            return Some(start);
        }
        offset = start + len;
    }
    None
}

/// Backslash-escapes every ASCII punctuation character, which CommonMark prints back as the plain
/// character. Trailing spaces are dropped from each line so none becomes a hard line break.
fn escape_markdown(tex: &str) -> String {
    let mut out = String::with_capacity(tex.len() * 2);
    for (i, line) in tex.split('\n').enumerate() {
        if i > 0 {
            out.push('\n');
        }
        for ch in line.trim_end().chars() {
            if ch.is_ascii_punctuation() {
                out.push('\\');
            }
            out.push(ch);
        }
    }
    out
}

fn escape_html(text: &str) -> String {
    text.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn inline_math_is_escaped_for_commonmark() {
        assert_eq!(convert("uses $$ O(n \\log{n}) $$ storage\n"), "uses \\\\(O\\(n \\\\log\\{n\\}\\)\\\\) storage\n");
    }

    #[test]
    fn underscores_and_stars_in_math_are_not_markdown() {
        assert_eq!(convert("$$ a_i * b_i $$ and\n"), "\\\\(a\\_i \\* b\\_i\\\\) and\n");
    }

    #[test]
    fn a_paragraph_of_math_alone_is_display_math() {
        assert_eq!(
            convert("Before:\n\n$$ X_k = \\sum x < y $$\n\nAfter\n"),
            "Before:\n\n<div>\n\\[X_k = \\sum x &lt; y\\]\n</div>\n\nAfter\n"
        );
    }

    #[test]
    fn math_after_text_in_the_same_paragraph_stays_inline() {
        assert_eq!(convert("is\n$$\nY = R + G\n$$\nmore\n"), "is\n\\\\(Y \\= R \\+ G\\\\)\nmore\n");
    }

    #[test]
    fn math_starting_a_paragraph_but_followed_by_text_is_inline() {
        assert_eq!(convert("$$ d $$ is the distance\n"), "\\\\(d\\\\) is the distance\n");
    }

    #[test]
    fn several_formulas_in_a_list_item() {
        assert_eq!(convert("* smaller $$ x $$ as $$ N_i $$.\n"), "* smaller \\\\(x\\\\) as \\\\(N\\_i\\\\).\n");
    }

    #[test]
    fn code_is_left_alone() {
        let fenced = "```latex\n$$ \\TeX $$\n```\n";
        assert_eq!(convert(fenced), fenced);
        let span = "use `$$ x $$` literally\n";
        assert_eq!(convert(span), span);
        let indented = "    $$ x $$\n";
        assert_eq!(convert(indented), indented);
    }

    #[test]
    fn html_blocks_are_left_alone() {
        let html = "<div class=\"quote\">\n$$ x $$\n</div>\n";
        assert_eq!(convert(html), html);
    }

    #[test]
    fn trailing_spaces_and_tex_line_breaks_survive() {
        assert_eq!(convert("x $$ a \\\\  \nb $$\n"), "x \\\\(a \\\\\\\\\nb\\\\)\n");
    }

    #[test]
    fn an_unclosed_dollar_pair_is_text() {
        assert_eq!(convert("costs $$5\n"), "costs $$5\n");
    }

    #[test]
    fn a_stray_closing_tag_in_prose_is_text() {
        assert_eq!(
            escape_stray_closing_tags("right before </body> tag in the file\n"),
            "right before &lt;/body&gt; tag in the file\n"
        );
    }

    #[test]
    fn matched_tags_code_and_html_blocks_keep_their_closing_tags() {
        let matched = "a <span class=\"x\">b</span> c\n";
        assert_eq!(escape_stray_closing_tags(matched), matched);
        let code = "use `</body>` here\n\n```html\n</body>\n```\n";
        assert_eq!(escape_stray_closing_tags(code), code);
        let html = "<div>\n</p>\n</div>\n";
        assert_eq!(escape_stray_closing_tags(html), html);
    }
}
