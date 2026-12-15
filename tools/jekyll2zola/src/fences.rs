//! Code fences from the Octopress years that CommonMark would read differently.
//!
//! * Octopress's backtick blocks take a title after the language: ```` ``` cpp POJ 2002 Squares ````.
//!   kramdown did not know them and printed them as paragraphs of raw text; Zola would refuse the
//!   info string. They become ```` ```cpp,name=POJ 2002 Squares ````: a code block whose title is
//!   in `data-name`, shown as Octopress's caption bar by the stylesheet.
//! * A fence indented into a list item, with its code lines at column 0, was code inside the list
//!   item for kramdown; CommonMark would end the list there. The code lines are indented to the
//!   fence.

use anyhow::{Result, bail};

pub fn convert(markdown: &str) -> Result<String> {
    let mut out = String::with_capacity(markdown.len());
    let mut open: Option<Fence> = None;
    for line in markdown.split_inclusive('\n') {
        match &open {
            Some(fence) if fence.closed_by(line) => {
                out.push_str(line);
                open = None;
            }
            Some(fence) => {
                let indent = line.len() - line.trim_start_matches(' ').len();
                if fence.indent > 0 && indent < fence.indent && !line.trim().is_empty() {
                    out.push_str(&" ".repeat(fence.indent));
                }
                out.push_str(line);
            }
            None => match Fence::open(line) {
                Some(fence) => {
                    out.push_str(&fence.opening_line(line)?);
                    open = Some(fence);
                }
                None => out.push_str(line),
            },
        }
    }
    Ok(out)
}

struct Fence {
    indent: usize,
    ch: char,
    len: usize,
}

impl Fence {
    fn open(line: &str) -> Option<Fence> {
        let rest = line.trim_start_matches(' ');
        let indent = line.len() - rest.len();
        let ch = rest.chars().next().filter(|c| *c == '`' || *c == '~')?;
        let len = rest.chars().take_while(|c| *c == ch).count();
        let info = &rest[len..];
        (len >= 3 && !(ch == '`' && info.contains('`'))).then_some(Fence { indent, ch, len })
    }

    fn closed_by(&self, line: &str) -> bool {
        let trimmed = line.trim();
        trimmed.chars().count() >= self.len && trimmed.chars().all(|c| c == self.ch)
    }

    /// The opening line, with an Octopress title moved into a `name` annotation.
    fn opening_line(&self, line: &str) -> Result<String> {
        let (body, newline) = line.strip_suffix('\n').map_or((line, ""), |b| (b, "\n"));
        let prefix = &body[..self.indent + self.len];
        let info = body[self.indent + self.len..].trim();
        let Some((lang, title)) = info.split_once(char::is_whitespace) else {
            return Ok(line.to_owned());
        };
        let title = title.trim();
        if title.contains(',') {
            bail!("a code block title with a comma cannot be a Zola annotation: {title:?}");
        }
        Ok(format!("{prefix}{lang},name={title}{newline}"))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_octopress_title_becomes_a_name_annotation() {
        let md = "Code:\n\n``` cpp How To Use Pair In C++\n#include <utility>\n```\n";
        assert_eq!(convert(md).unwrap(), "Code:\n\n```cpp,name=How To Use Pair In C++\n#include <utility>\n```\n");
    }

    #[test]
    fn plain_fences_are_untouched() {
        let md = "``` bash\nls\n```\n\n```python\nprint(1)\n```\n~~~\nx\n~~~\n";
        assert_eq!(convert(md).unwrap(), md);
    }

    #[test]
    fn code_at_column_zero_is_indented_to_its_fence() {
        let md = "3. Check:\n\n    ```\n[ec2-user ~]$ sudo file -s /dev/xvdf\n\n/dev/xvdf: data\n    ```\n";
        assert_eq!(
            convert(md).unwrap(),
            "3. Check:\n\n    ```\n    [ec2-user ~]$ sudo file -s /dev/xvdf\n\n    /dev/xvdf: data\n    ```\n"
        );
    }

    #[test]
    fn code_already_indented_to_its_fence_is_untouched() {
        let md = "    ```bash,linenos\n    $ lsblk\n      NAME\n    ```\n";
        assert_eq!(convert(md).unwrap(), md);
    }

    #[test]
    fn titles_inside_code_are_not_fences() {
        let md = "````\n``` cpp Not A Fence\n````\n";
        assert_eq!(convert(md).unwrap(), md);
    }

    #[test]
    fn a_title_with_a_comma_is_an_error() {
        assert!(convert("``` cpp One, Two\nx\n```\n").is_err());
    }
}
