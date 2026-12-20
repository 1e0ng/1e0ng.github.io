//! The Liquid in a Jekyll document's body, turned into plain Markdown and HTML.
//!
//! Jekyll ran Liquid first and kramdown second, so this pass leaves Markdown for Zola's
//! CommonMark renderer and HTML that kramdown would have passed through untouched:
//!
//! * `{% highlight lang [linenos] %}` becomes a fenced code block (`lang,linenos`).
//! * `{% quote %}` (the jekyll_quote gem) becomes the same `<div class="quote">` it printed.
//! * `{% img ... %}` (Octopress's image tag) becomes the same `<img>` it printed.
//! * `{% raw %}` keeps its body verbatim.
//! * `{{ root_url }}` printed nothing inside a post, so it becomes nothing.
//!
//! Every other tag or expression is an error, so nothing is guessed.

use anyhow::{Context, Result, bail};
use regex::Regex;
use std::sync::LazyLock;

/// Converts the Liquid in a document body.
pub fn convert(body: &str) -> Result<String> {
    let mut out = String::with_capacity(body.len());
    let mut rest = body;
    while let Some(start) = next_liquid(rest) {
        out.push_str(&rest[..start]);
        rest = &rest[start..];
        if rest.starts_with("{{") {
            let end = rest.find("}}").context("a `{{` expression is never closed")?;
            out.push_str(&expression(&rest[2..end])?);
            rest = &rest[end + 2..];
            continue;
        }
        let tag = Tag::parse(rest)?;
        rest = &rest[tag.len..];
        match tag.name {
            "highlight" => {
                let (code, after) = block_body(rest, "highlight")?;
                rest = after;
                let indent = line_indent(&out).context("`{% highlight %}` must start its own line")?;
                let rest_of_line = rest.split('\n').next().unwrap_or("");
                if !rest_of_line.trim().is_empty() {
                    bail!("text follows `{{% endhighlight %}}` on its line: {rest_of_line:?}");
                }
                let code = convert_inside_code(code)?;
                out.truncate(out.len() - indent.len());
                out.push_str(&fenced_block(&indent, &highlight_info(tag.args)?, &code));
            }
            "quote" => {
                if !tag.args.is_empty() {
                    bail!("`{{% quote {} %}}` takes arguments this converter does not know", tag.args);
                }
                let (inner, after) = block_body(rest, "quote")?;
                rest = after;
                out.push_str(&quote_block(&convert(inner)?));
            }
            "raw" => {
                let (inner, after) = block_body(rest, "raw")?;
                rest = after;
                out.push_str(inner);
            }
            "img" => out.push_str(&image_tag(tag.args)?),
            other => bail!("unsupported Liquid tag `{{% {other} %}}`"),
        }
    }
    out.push_str(rest);
    Ok(out)
}

/// Inside a highlight block Liquid still ran, so expressions are replaced but nothing else.
fn convert_inside_code(code: &str) -> Result<String> {
    let mut out = String::with_capacity(code.len());
    let mut rest = code;
    while let Some(start) = next_liquid(rest) {
        out.push_str(&rest[..start]);
        rest = &rest[start..];
        if rest.starts_with("{{") {
            let end = rest.find("}}").context("a `{{` expression is never closed")?;
            out.push_str(&expression(&rest[2..end])?);
            rest = &rest[end + 2..];
        } else {
            let tag = Tag::parse(rest)?;
            if tag.name != "raw" {
                bail!("unsupported Liquid tag `{{% {} %}}` inside a highlight block", tag.name);
            }
            let (inner, after) = block_body(&rest[tag.len..], "raw")?;
            out.push_str(inner);
            rest = after;
        }
    }
    out.push_str(rest);
    Ok(out)
}

fn next_liquid(text: &str) -> Option<usize> {
    match (text.find("{%"), text.find("{{")) {
        (Some(a), Some(b)) => Some(a.min(b)),
        (a, b) => a.or(b),
    }
}

/// What a `{{ ... }}` expression printed on the live site.
fn expression(inner: &str) -> Result<String> {
    match inner.trim() {
        // `root_url` is only assigned by the default layout, after the post body is rendered.
        "root_url" => Ok(String::new()),
        other => bail!("unsupported Liquid expression `{{{{ {other} }}}}`"),
    }
}

struct Tag<'a> {
    name: &'a str,
    args: &'a str,
    /// Length of the whole `{% ... %}` text.
    len: usize,
}

impl<'a> Tag<'a> {
    fn parse(text: &'a str) -> Result<Tag<'a>> {
        let end = text.find("%}").context("a `{%` tag is never closed")?;
        let inner = &text[2..end];
        if inner.starts_with('-') || inner.ends_with('-') {
            bail!("Liquid whitespace control (`{{%-`) is not supported: {:?}", &text[..end + 2]);
        }
        let inner = inner.trim();
        let (name, args) = inner.split_once(char::is_whitespace).unwrap_or((inner, ""));
        Ok(Tag { name, args: args.trim(), len: end + 2 })
    }
}

/// The body of a block tag and the text after its end tag.
fn block_body<'a>(text: &'a str, name: &str) -> Result<(&'a str, &'a str)> {
    static END: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"\{%\s*end(\w+)\s*%\}").unwrap());
    for found in END.captures_iter(text) {
        if &found[1] == name {
            let whole = found.get(0).unwrap();
            return Ok((&text[..whole.start()], &text[whole.end()..]));
        }
    }
    bail!("`{{% {name} %}}` has no `{{% end{name} %}}`")
}

/// The whitespace before the cursor on the current output line, if only whitespace is there.
fn line_indent(out: &str) -> Option<String> {
    let line_start = out.rfind('\n').map_or(0, |i| i + 1);
    let current = &out[line_start..];
    current.chars().all(|c| c == ' ').then(|| current.to_owned())
}

/// The fence info string for `{% highlight lang [linenos] %}`.
fn highlight_info(args: &str) -> Result<String> {
    let mut words = args.split_whitespace();
    let lang = words.next().context("`{% highlight %}` without a language")?;
    let mut info = giallo_language(lang).to_owned();
    for option in words {
        match option {
            "linenos" | "linenos=table" => info.push_str(",linenos"),
            other => bail!("unsupported highlight option `{other}`"),
        }
    }
    Ok(info)
}

/// Rouge language names that Zola's highlighter (giallo) calls something else.
fn giallo_language(rouge: &str) -> &str {
    match rouge {
        // giallo has no JSP grammar; the one JSP sample is a Java scriptlet.
        "jsp" => "java",
        other => other,
    }
}

/// A fenced code block. Jekyll strips leading and trailing line breaks from the code. When the
/// tag was indented (inside a list item), every line is indented too, so the block stays in it.
fn fenced_block(indent: &str, info: &str, code: &str) -> String {
    let mut code = code.trim_matches(|c| c == '\n' || c == '\r');
    // The indentation in front of an indented `{% endhighlight %}` is not a line of code (rouge
    // numbered it as one, an empty last line).
    if let Some((head, last)) = code.rsplit_once('\n')
        && last.trim().is_empty()
    {
        code = head.trim_end_matches(['\n', '\r']);
    }
    let longest_backticks = code.split(|c| c != '`').map(str::len).max().unwrap_or(0);
    let fence = "`".repeat(longest_backticks.max(2) + 1);
    let mut block = format!("{indent}{fence}{info}\n");
    for line in code.split('\n') {
        if !line.is_empty() {
            block.push_str(indent);
        }
        block.push_str(line);
        block.push('\n');
    }
    block.push_str(indent);
    block.push_str(&fence);
    block
}

/// The jekyll_quote gem printed `<div class="quote">` around the raw body, which kramdown left
/// alone. CommonMark ends an HTML block at a blank line, so blank lines inside are dropped; HTML
/// collapses that whitespace anyway.
fn quote_block(body: &str) -> String {
    let mut block = String::from("<div class=\"quote\">\n");
    for line in body.lines().filter(|l| !l.trim().is_empty()) {
        block.push_str(line);
        block.push('\n');
    }
    block.push_str("</div>\n");
    block
}

/// Octopress's image tag: `{% img [class names] /path [width [height]] [title text | "title" ["alt"]] %}`,
/// printed exactly as `_plugins/image_tag.rb` did.
fn image_tag(markup: &str) -> Result<String> {
    static IMG: LazyLock<Regex> = LazyLock::new(|| {
        Regex::new(
            r#"(?i)^(?P<class>\S.*\s+)?(?P<src>(?:https?://|/|\S+/)\S+)(?:\s+(?P<width>\d+))?(?:\s+(?P<height>\d+))?(?P<title>\s+.+)?"#,
        )
        .unwrap()
    });
    static TITLE_ALT: LazyLock<Regex> =
        LazyLock::new(|| Regex::new(r#"(?:"|')(?P<title>[^"']+)?(?:"|')\s+(?:"|')(?P<alt>[^"']+)?(?:"|')"#).unwrap());
    let found = IMG.captures(markup).with_context(|| format!("`{{% img {markup} %}}` is not an image tag"))?;
    let get = |name: &str| found.name(name).map(|m| m.as_str().trim().to_owned());
    let class = get("class").map(|c| c.replace('"', ""));
    let mut title = get("title");
    let mut alt = None;
    if let Some(text) = title.clone() {
        if let Some(pair) = TITLE_ALT.captures(&text) {
            title = pair.name("title").map(|m| m.as_str().to_owned());
            alt = pair.name("alt").map(|m| m.as_str().to_owned());
        } else {
            let escaped = text.replace('"', "&#34;");
            title = Some(escaped.clone());
            alt = Some(escaped);
        }
    }
    let attributes = [
        ("class", class),
        ("src", get("src")),
        ("width", get("width")),
        ("height", get("height")),
        ("title", title),
        ("alt", alt),
    ];
    let attributes: Vec<String> =
        attributes.into_iter().filter_map(|(k, v)| v.map(|v| format!("{k}=\"{v}\""))).collect();
    Ok(format!("<img {}>", attributes.join(" ")))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn highlight_becomes_a_fenced_block_with_line_numbers() {
        let body = "Install:\n\n{% highlight bash linenos %}\npip install x\n{% endhighlight %}\n\nDone.\n";
        assert_eq!(convert(body).unwrap(), "Install:\n\n```bash,linenos\npip install x\n```\n\nDone.\n");
    }

    #[test]
    fn highlight_without_line_numbers_and_with_blank_edges() {
        let body = "{% highlight python %}\n\n\nprint(1)\n\n{% endhighlight %}\n";
        assert_eq!(convert(body).unwrap(), "```python\nprint(1)\n```\n");
    }

    #[test]
    fn highlight_keeps_code_verbatim_including_markdown_and_dollars() {
        let body = "{% highlight latex linenos %}\n*not emphasis* $$ \\TeX $$ <b>\n{% endhighlight %}\n";
        assert_eq!(convert(body).unwrap(), "```latex,linenos\n*not emphasis* $$ \\TeX $$ <b>\n```\n");
    }

    #[test]
    fn a_fence_grows_past_backticks_in_the_code() {
        let body = "{% highlight bash %}\necho ```\n{% endhighlight %}\n";
        assert_eq!(convert(body).unwrap(), "````bash\necho ```\n````\n");
    }

    #[test]
    fn an_indented_highlight_stays_inside_its_list_item() {
        let body =
            "2. Run:\n\n    {% highlight bash linenos %}\n$ lsblk\n\nNAME\n    {% endhighlight %}\n\n    After.\n";
        assert_eq!(
            convert(body).unwrap(),
            "2. Run:\n\n    ```bash,linenos\n    $ lsblk\n\n    NAME\n    ```\n\n    After.\n"
        );
    }

    #[test]
    fn root_url_prints_nothing_even_inside_code() {
        let body = "{% highlight html linenos %}\n<script src=\"{{ root_url }}/mathjax/MathJax.js\"></script>\n{% endhighlight %}\n";
        assert_eq!(convert(body).unwrap(), "```html,linenos\n<script src=\"/mathjax/MathJax.js\"></script>\n```\n");
    }

    #[test]
    fn jsp_is_highlighted_as_java() {
        assert_eq!(
            convert("{% highlight jsp linenos %}\n<% x(); %>\n{% endhighlight %}\n").unwrap(),
            "```java,linenos\n<% x(); %>\n```\n"
        );
    }

    #[test]
    fn quote_becomes_one_html_block_without_blank_lines() {
        let body = "Then,\n{%quote%}\n\nFirst line\n\nSecond -----\n{% endquote %}\n\nAfter\n";
        assert_eq!(
            convert(body).unwrap(),
            "Then,\n<div class=\"quote\">\nFirst line\nSecond -----\n</div>\n\n\nAfter\n"
        );
    }

    #[test]
    fn raw_keeps_liquid_verbatim() {
        assert_eq!(convert("a {% raw %}{{ x }} {% y %}{% endraw %} b").unwrap(), "a {{ x }} {% y %} b");
    }

    #[test]
    fn img_matches_the_octopress_plugin() {
        assert_eq!(convert("{% img /images/ninja.png %}").unwrap(), "<img src=\"/images/ninja.png\">");
        assert_eq!(
            convert("{% img left half http://site.com/images/ninja.png Ninja Attack! %}").unwrap(),
            "<img class=\"left half\" src=\"http://site.com/images/ninja.png\" title=\"Ninja Attack!\" alt=\"Ninja Attack!\">"
        );
        assert_eq!(
            convert(r#"{% img left half http://site.com/images/ninja.png 150 150 "Ninja Attack!" "Ninja in attack posture" %}"#)
                .unwrap(),
            "<img class=\"left half\" src=\"http://site.com/images/ninja.png\" width=\"150\" height=\"150\" title=\"Ninja Attack!\" alt=\"Ninja in attack posture\">"
        );
    }

    #[test]
    fn unknown_tags_and_expressions_are_errors() {
        assert!(convert("{% include foo.html %}").is_err());
        assert!(convert("{% gist 1234 %}").is_err());
        assert!(convert("{{ site.url }}").is_err());
        assert!(convert("{% highlight bash %}\nx\n").is_err());
        assert!(convert("{% highlight bash wrap %}\nx\n{% endhighlight %}\n").is_err());
        assert!(convert("{%- raw -%}x{% endraw %}").is_err());
        assert!(convert("text {% highlight bash %}\nx\n{% endhighlight %}\n").is_err());
    }
}
