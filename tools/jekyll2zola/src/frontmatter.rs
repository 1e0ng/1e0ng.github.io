//! Jekyll's YAML front matter, read strictly, and written back as Zola's TOML front matter.
//!
//! Every key the blog uses is handled on purpose; an unknown key is an error, so nothing is
//! dropped without a decision.

use anyhow::{Context, Result, bail};
use jiff::{Timestamp, fmt::strtime, tz::TimeZone};
use yaml_rust2::{Yaml, YamlLoader};

/// Which Jekyll layout a document used.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Layout {
    Post,
    Page,
}

/// The front matter of one Jekyll document.
#[derive(Debug, Clone, PartialEq)]
pub struct FrontMatter {
    pub layout: Layout,
    pub title: String,
    pub date: Option<Timestamp>,
    pub slug: Option<String>,
    pub categories: Vec<String>,
    pub tags: Vec<String>,
    pub comments: bool,
    pub published: bool,
    pub wordpress_id: Option<i64>,
    pub post_format: Vec<String>,
    pub sharing: Option<bool>,
    pub footer: Option<bool>,
}

/// Splits a Jekyll document into its YAML front matter and its body.
pub fn split(source: &str) -> Result<(&str, &str)> {
    let rest = source
        .strip_prefix("---\n")
        .context("the document does not start with a `---` front matter line")?;
    let end = rest
        .find("\n---\n")
        .map(|i| (i, i + "\n---\n".len()))
        .or_else(|| rest.strip_suffix("\n---").map(|yaml| (yaml.len(), rest.len())))
        .context("the front matter has no closing `---` line")?;
    Ok((&rest[..end.0], &rest[end.1..]))
}

/// Parses the YAML of a front matter block.
pub fn parse(yaml: &str) -> Result<FrontMatter> {
    let docs = YamlLoader::load_from_str(yaml).context("the front matter is not valid YAML")?;
    let [doc] = docs.as_slice() else {
        bail!("the front matter holds {} YAML documents, not one", docs.len());
    };
    let Yaml::Hash(map) = doc else {
        bail!("the front matter is not a YAML mapping");
    };

    let mut layout = None;
    let mut title = None;
    let mut fm = FrontMatter {
        layout: Layout::Post,
        title: String::new(),
        date: None,
        slug: None,
        categories: Vec::new(),
        tags: Vec::new(),
        comments: false,
        published: true,
        wordpress_id: None,
        post_format: Vec::new(),
        sharing: None,
        footer: None,
    };
    for (key, value) in map {
        let key = key.as_str().context("a front matter key is not a string")?;
        let field = || format!("front matter key `{key}`");
        match key {
            "layout" => {
                layout = Some(match scalar(value).with_context(field)?.as_str() {
                    "post" => Layout::Post,
                    "page" => Layout::Page,
                    other => bail!("unknown layout `{other}`"),
                })
            }
            "title" => title = Some(scalar(value).with_context(field)?),
            "date" => fm.date = Some(parse_date(&scalar(value).with_context(field)?)?),
            "slug" => fm.slug = Some(scalar(value).with_context(field)?),
            "categories" => fm.categories = list(value).with_context(field)?,
            "tags" => fm.tags = list(value).with_context(field)?,
            "post_format" => fm.post_format = list(value).with_context(field)?,
            "comments" => fm.comments = boolean(value).with_context(field)?,
            "published" => fm.published = boolean(value).with_context(field)?,
            "sharing" => fm.sharing = Some(boolean(value).with_context(field)?),
            "footer" => fm.footer = Some(boolean(value).with_context(field)?),
            "wordpress_id" => match value {
                Yaml::Integer(id) => fm.wordpress_id = Some(*id),
                other => bail!("wordpress_id is not an integer: {other:?}"),
            },
            other => bail!("unknown front matter key `{other}`"),
        }
    }
    fm.layout = layout.context("the front matter has no layout")?;
    fm.title = title.context("the front matter has no title")?;
    Ok(fm)
}

/// A scalar as text, the way Liquid prints it.
fn scalar(value: &Yaml) -> Result<String> {
    Ok(match value {
        Yaml::String(s) => s.clone(),
        Yaml::Integer(i) => i.to_string(),
        Yaml::Real(r) => r.clone(),
        Yaml::Boolean(b) => b.to_string(),
        other => bail!("expected a scalar, found {other:?}"),
    })
}

/// A YAML list of scalars. Jekyll also takes a single string and splits it on whitespace.
fn list(value: &Yaml) -> Result<Vec<String>> {
    match value {
        Yaml::Array(items) => items.iter().map(scalar).collect(),
        Yaml::String(s) => Ok(s.split_whitespace().map(str::to_owned).collect()),
        Yaml::Null => Ok(Vec::new()),
        other => bail!("expected a list, found {other:?}"),
    }
}

fn boolean(value: &Yaml) -> Result<bool> {
    match value {
        Yaml::Boolean(b) => Ok(*b),
        other => bail!("expected true or false, found {other:?}"),
    }
}

/// Parses a Jekyll date. A date without an offset is in the build machine's zone, which for the
/// live site was GitHub's runner: UTC.
pub fn parse_date(text: &str) -> Result<Timestamp> {
    let text = text.trim();
    for format in ["%Y-%m-%d %H:%M:%S %z", "%Y-%m-%d %H:%M %z"] {
        if let Ok(parsed) = strtime::parse(format, text) {
            return parsed.to_timestamp().with_context(|| format!("date `{text}`"));
        }
    }
    for format in ["%Y-%m-%d %H:%M:%S", "%Y-%m-%d %H:%M"] {
        if let Ok(parsed) = strtime::parse(format, text) {
            let civil = parsed.to_datetime().with_context(|| format!("date `{text}`"))?;
            return TimeZone::UTC.to_timestamp(civil).with_context(|| format!("date `{text}`"));
        }
    }
    bail!("unrecognised date `{text}`")
}

/// One TOML line, `key = value`, with the value escaped by the toml crate.
pub fn toml_line(key: &str, value: impl Into<toml::Value>) -> String {
    format!("{key} = {}\n", value.into())
}

/// A TOML datetime for a timestamp, always in UTC.
pub fn toml_datetime(ts: Timestamp) -> toml::Value {
    let text = ts.strftime("%Y-%m-%dT%H:%M:%SZ").to_string();
    toml::Value::Datetime(text.parse().expect("a formatted UTC timestamp is a valid TOML datetime"))
}

pub fn toml_strings(items: &[String]) -> toml::Value {
    toml::Value::Array(items.iter().cloned().map(toml::Value::String).collect())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn splits_front_matter_from_body() {
        let (yaml, body) = split("---\ntitle: x\n---\nhello\n---\nworld\n").unwrap();
        assert_eq!(yaml, "title: x");
        assert_eq!(body, "hello\n---\nworld\n");
    }

    #[test]
    fn split_rejects_a_document_without_front_matter() {
        assert!(split("hello").is_err());
        assert!(split("---\ntitle: x\n").is_err());
    }

    #[test]
    fn parses_a_wordpress_era_post() {
        let fm = parse(
            "comments: true\ndate: 2011-03-01 14:50:44\nlayout: post\nslug: poj-1129-channel-allocation\n\
             title: POJ 1129 Channel Allocation Report\nwordpress_id: 357\ncategories:\n- Problems\n\
             tags:\n- '1129'\n- POJ\n- 2011\n",
        )
        .unwrap();
        assert_eq!(fm.layout, Layout::Post);
        assert_eq!(fm.title, "POJ 1129 Channel Allocation Report");
        assert_eq!(fm.slug.as_deref(), Some("poj-1129-channel-allocation"));
        assert_eq!(fm.date.unwrap().to_string(), "2011-03-01T14:50:44Z");
        assert_eq!(fm.categories, ["Problems"]);
        assert_eq!(fm.tags, ["1129", "POJ", "2011"]);
        assert!(fm.comments);
        assert!(fm.published);
        assert_eq!(fm.wordpress_id, Some(357));
    }

    #[test]
    fn a_category_string_is_split_on_whitespace_like_jekyll() {
        let fm = parse("layout: post\ntitle: t\ncategories: Linux Server\n").unwrap();
        assert_eq!(fm.categories, ["Linux", "Server"]);
    }

    #[test]
    fn unknown_keys_and_layouts_are_errors() {
        assert!(parse("layout: post\ntitle: t\nauthor: someone\n").is_err());
        assert!(parse("layout: draft\ntitle: t\n").is_err());
        assert!(parse("title: t\n").is_err());
        assert!(parse("layout: post\n").is_err());
    }

    #[test]
    fn page_flags_are_read() {
        let fm = parse("layout: page\ntitle: t\npublished: false\nsharing: true\nfooter: false\n").unwrap();
        assert_eq!(fm.layout, Layout::Page);
        assert!(!fm.published);
        assert_eq!(fm.sharing, Some(true));
        assert_eq!(fm.footer, Some(false));
    }

    #[test]
    fn dates_with_offsets_become_utc() {
        assert_eq!(parse_date("2022-06-28 00:17:12 +0800").unwrap().to_string(), "2022-06-27T16:17:12Z");
        assert_eq!(parse_date("2015-01-11 22:56 +0800").unwrap().to_string(), "2015-01-11T14:56:00Z");
        assert_eq!(parse_date("2014-01-01 10:00:00 -0500").unwrap().to_string(), "2014-01-01T15:00:00Z");
    }

    #[test]
    fn dates_without_offsets_are_utc() {
        assert_eq!(parse_date("2013-09-15 00:10").unwrap().to_string(), "2013-09-15T00:10:00Z");
        assert_eq!(parse_date("2011-03-01 14:50:44").unwrap().to_string(), "2011-03-01T14:50:44Z");
    }

    #[test]
    fn unknown_date_formats_are_errors() {
        assert!(parse_date("March 1, 2011").is_err());
        assert!(parse_date("2011-03-01").is_err());
    }

    #[test]
    fn toml_lines_escape_their_values() {
        let line = toml_line("title", "Resolve Error \"version\" \\ path");
        let parsed: toml::Table = line.parse().unwrap();
        assert_eq!(parsed["title"].as_str(), Some("Resolve Error \"version\" \\ path"));
    }

    #[test]
    fn toml_datetimes_are_utc() {
        let value = toml_datetime(parse_date("2022-06-28 00:17:12 +0800").unwrap());
        assert_eq!(toml_line("date", value), "date = 2022-06-27T16:17:12Z\n");
    }
}
