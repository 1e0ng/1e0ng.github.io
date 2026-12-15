//! Content parity: the visible text of every HTML page's `<div id="content">` (the article,
//! comments section and sidebar), old against new, with tags removed, entities decoded,
//! whitespace collapsed and code line numbers left out.

use anyhow::{Context, Result};
use std::fs;
use std::path::Path;

pub fn run(old: &Path, new: &Path) -> Result<()> {
    let mut pages = Vec::new();
    for entry in walkdir::WalkDir::new(old).sort_by_file_name() {
        let entry = entry?;
        let relative = entry.path().strip_prefix(old)?.to_str().context("non-UTF-8 path")?.to_owned();
        if entry.file_type().is_file() && relative.ends_with(".html") && !relative.starts_with("mathjax/") {
            pages.push(relative);
        }
    }
    let mut identical = 0;
    let mut differing = Vec::new();
    for page in &pages {
        let old_html = fs::read_to_string(old.join(page))?;
        let Ok(new_html) = fs::read_to_string(new.join(page)) else {
            differing.push(format!("{page}: missing on the new site"));
            continue;
        };
        let (Some(old_content), Some(new_content)) = (content_div(&old_html), content_div(&new_html)) else {
            differing.push(format!("{page}: no <div id=\"content\">"));
            continue;
        };
        let (a, b) = (visible_text(old_content), visible_text(new_content));
        if compact(&a) == compact(&b) {
            identical += 1;
        } else {
            differing.push(format!("{page}:\n{}", first_difference(&a, &b)));
        }
    }
    println!("{identical} of {} pages have the same visible text (whitespace aside).", pages.len());
    for line in &differing {
        println!("\n{line}");
    }
    Ok(())
}

/// The inner HTML of `<div id="content">`, matched by counting nested `<div>`s.
pub fn content_div(html: &str) -> Option<&str> {
    let open = "<div id=\"content\">";
    let start = html.find(open)? + open.len();
    let mut depth = 1;
    let mut pos = start;
    while depth > 0 {
        let next_open = html[pos..].find("<div").map(|i| pos + i);
        let next_close = html[pos..].find("</div>").map(|i| pos + i)?;
        match next_open {
            Some(o) if o < next_close => {
                depth += 1;
                pos = o + 4;
            }
            _ => {
                depth -= 1;
                pos = next_close + 6;
            }
        }
    }
    Some(&html[start..pos - 6])
}

/// Text a reader sees, minus code line numbers (rouge's gutter, giallo's number spans).
pub fn visible_text(html: &str) -> String {
    let mut html = remove_between(html, "<!--", "-->");
    html = remove_between(&html, "<script", "</script>");
    html = remove_between(&html, "<style", "</style>");
    html = remove_between(&html, "<td class=\"gutter gl\">", "</td>");
    html = remove_line_number_spans(&html);
    let mut text = String::with_capacity(html.len());
    let mut in_tag = false;
    for ch in html.chars() {
        match ch {
            '<' => in_tag = true,
            '>' if in_tag => {
                in_tag = false;
                text.push(' ');
            }
            _ if !in_tag => text.push(ch),
            _ => {}
        }
    }
    let decoded = decode_entities(&text);
    decoded.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// Giallo's `<span … class="giallo-ln"> 12</span>`, whatever the attribute order.
fn remove_line_number_spans(html: &str) -> String {
    let mut out = String::with_capacity(html.len());
    let mut rest = html;
    while let Some(marker) = rest.find("class=\"giallo-ln\"") {
        let Some(open) = rest[..marker].rfind("<span") else { break };
        let Some(close) = rest[marker..].find("</span>") else { break };
        out.push_str(&rest[..open]);
        rest = &rest[marker + close + "</span>".len()..];
    }
    out.push_str(rest);
    out
}

/// The text without any whitespace: kramdown and rouge put spaces where CommonMark and giallo
/// put none (between code tokens, around tags), and that is not a difference a reader sees.
fn compact(text: &str) -> String {
    text.chars().filter(|c| !c.is_whitespace()).collect()
}

fn remove_between(text: &str, start: &str, end: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut rest = text;
    while let Some(i) = rest.find(start) {
        out.push_str(&rest[..i]);
        match rest[i..].find(end) {
            Some(j) => rest = &rest[i + j + end.len()..],
            None => {
                rest = "";
            }
        }
    }
    out.push_str(rest);
    out
}

fn decode_entities(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut rest = text;
    while let Some(i) = rest.find('&') {
        out.push_str(&rest[..i]);
        rest = &rest[i..];
        let Some(end) = rest.find(';').filter(|e| *e <= 10) else {
            out.push('&');
            rest = &rest[1..];
            continue;
        };
        let name = &rest[1..end];
        let decoded = match name {
            "amp" => Some('&'),
            "lt" => Some('<'),
            "gt" => Some('>'),
            "quot" => Some('"'),
            "apos" => Some('\''),
            "nbsp" => Some(' '),
            "laquo" => Some('«'),
            "raquo" => Some('»'),
            "larr" => Some('←'),
            "rarr" => Some('→'),
            "copy" => Some('©'),
            _ => name
                .strip_prefix("#x")
                .or_else(|| name.strip_prefix("#X"))
                .and_then(|hex| u32::from_str_radix(hex, 16).ok())
                .or_else(|| name.strip_prefix('#').and_then(|dec| dec.parse().ok()))
                .and_then(char::from_u32),
        };
        match decoded {
            Some(ch) => {
                out.push(ch);
                rest = &rest[end + 1..];
            }
            None => {
                out.push('&');
                rest = &rest[1..];
            }
        }
    }
    out.push_str(rest);
    out
}

/// Some context around the first non-whitespace character where two texts differ.
fn first_difference(a: &str, b: &str) -> String {
    let (ca, cb) = (compact(a), compact(b));
    let same = ca.chars().zip(cb.chars()).take_while(|(x, y)| x == y).count();
    let window = |text: &str| -> String {
        // Find where the `same`-th non-whitespace character sits in the spaced text.
        let mut seen = 0;
        let mut at = text.chars().count();
        for (i, ch) in text.chars().enumerate() {
            if seen == same {
                at = i;
                break;
            }
            if !ch.is_whitespace() {
                seen += 1;
            }
        }
        let chars: Vec<char> = text.chars().collect();
        let from = at.saturating_sub(60);
        let to = (at + 100).min(chars.len());
        chars[from..to].iter().collect()
    };
    format!("  old: …{}…\n  new: …{}…", window(a), window(b))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn content_div_counts_nested_divs() {
        let html = "<div id=\"main\"><div id=\"content\"><div>a</div><p>b</p></div></div><footer>x</footer>";
        assert_eq!(content_div(html), Some("<div>a</div><p>b</p>"));
    }

    #[test]
    fn visible_text_drops_markup_numbers_and_comments() {
        let html = "<p>It&rsquo;s &lt;b&gt; <em>x</em><!--more--></p>\
            <table><td class=\"gutter gl\"><pre>1\n2</pre></td><td><pre>code</pre></td></table>\
            <span class=\"giallo-l\"><span aria-hidden=\"true\" class=\"giallo-ln\"> 1</span>more</span><script>var x;</script>";
        assert_eq!(visible_text(html), "It&rsquo;s <b> x code more");
    }

    #[test]
    fn whitespace_is_not_a_difference() {
        assert_eq!(compact("clear all ;"), compact("clear all;"));
        assert_ne!(compact("clear all"), compact("clear al"));
    }

    #[test]
    fn numeric_entities_are_decoded() {
        assert_eq!(decode_entities("&#8217;&#x2019;&#39;&amp;amp;"), "’’'&amp;");
    }

    #[test]
    fn differences_show_both_sides() {
        let shown = first_difference("same start, old end", "same start, new end");
        assert!(shown.contains("old: …same start, old end…"));
        assert!(shown.contains("new: …same start, new end…"));
    }
}
