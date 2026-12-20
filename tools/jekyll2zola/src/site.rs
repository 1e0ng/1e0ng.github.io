//! Walks the Jekyll site and writes its posts and pages as Zola content.
//!
//! * `_posts/YYYY-MM-DD-name.markdown` → `content/posts/<slug>.md`, served at `/posts/<slug>/`,
//!   where the slug is the front matter's `slug` if set, else the filename's, as Jekyll did.
//! * `dir/index.markdown` and `dir/name.markdown` → `content/pages/…md` with `path = "dir"` or
//!   `"dir/name"`, the pretty URLs Jekyll gave pages.

use crate::frontmatter::{self, FrontMatter, Layout, toml_datetime, toml_line, toml_strings};
use crate::{fences, liquid, math};
use anyhow::{Context, Result, bail, ensure};
use std::fs;
use std::path::{Path, PathBuf};

/// The page directories of the Jekyll site; everything else is a template, an asset or Jekyll's.
pub const PAGE_DIRS: &[&str] = &["about", "bookmarks", "portfolio"];

#[derive(Debug, Default)]
pub struct Report {
    pub posts: usize,
    pub pages: usize,
    pub drafts: usize,
}

pub fn convert_site(jekyll: &Path, content: &Path) -> Result<Report> {
    let mut report = Report::default();
    let posts_dir = content.join("posts");
    let pages_dir = content.join("pages");
    fs::create_dir_all(&posts_dir)?;
    fs::create_dir_all(&pages_dir)?;

    let mut slugs = std::collections::BTreeSet::new();
    for entry in sorted_files(&jekyll.join("_posts"))? {
        let converted = convert_post(&entry).with_context(|| format!("converting {}", entry.display()))?;
        ensure!(slugs.insert(converted.slug.clone()), "two posts share the slug `{}`", converted.slug);
        fs::write(posts_dir.join(format!("{}.md", converted.slug)), converted.text)?;
        report.posts += 1;
    }

    for dir in PAGE_DIRS {
        for entry in walkdir::WalkDir::new(jekyll.join(dir)).sort_by_file_name() {
            let entry = entry?;
            let path = entry.path();
            if path.extension().and_then(|e| e.to_str()) != Some("markdown") {
                continue;
            }
            let relative = path.strip_prefix(jekyll)?;
            let url_path = page_url_path(relative)?;
            let converted = convert_page(path, &url_path).with_context(|| format!("converting {}", path.display()))?;
            fs::write(pages_dir.join(format!("{}.md", url_path.replace('/', "--"))), converted.text)?;
            report.pages += 1;
            report.drafts += usize::from(converted.draft);
        }
    }
    Ok(report)
}

fn sorted_files(dir: &Path) -> Result<Vec<PathBuf>> {
    let mut files: Vec<PathBuf> = fs::read_dir(dir)
        .with_context(|| format!("reading {}", dir.display()))?
        .map(|e| e.map(|e| e.path()))
        .collect::<std::io::Result<_>>()?;
    files.sort();
    Ok(files)
}

/// `about/index.markdown` → `about`; `portfolio/soj/index.markdown` → `portfolio/soj`;
/// `bookmarks/classic-of-poetry/11.markdown` → `bookmarks/classic-of-poetry/11`.
pub fn page_url_path(relative: &Path) -> Result<String> {
    let text = relative.to_str().context("a non-UTF-8 path")?;
    let stem = text.strip_suffix(".markdown").context("not a .markdown file")?;
    Ok(stem.strip_suffix("/index").unwrap_or(stem).to_owned())
}

pub struct ConvertedPost {
    pub slug: String,
    pub text: String,
}

pub fn convert_post(path: &Path) -> Result<ConvertedPost> {
    let file_name = path.file_name().and_then(|n| n.to_str()).context("a non-UTF-8 file name")?;
    let file_slug = post_file_slug(file_name)?;
    let source = read_source(path)?;
    let (yaml, body) = frontmatter::split(&source)?;
    let fm = frontmatter::parse(yaml)?;
    ensure!(fm.layout == Layout::Post, "a post with layout `page`");
    ensure!(fm.published, "an unpublished post");
    ensure!(fm.sharing.is_none() && fm.footer.is_none(), "page-only keys on a post");
    let slug = fm.slug.clone().unwrap_or(file_slug);
    let text = post_document(&fm, &slug, &convert_body(body)?)?;
    Ok(ConvertedPost { slug, text })
}

/// `2013-05-07-a-python-implementation.markdown` → `a-python-implementation`.
pub fn post_file_slug(file_name: &str) -> Result<String> {
    let stem = file_name.strip_suffix(".markdown").context("a post that is not a .markdown file")?;
    let bytes = stem.as_bytes();
    let dated = bytes.len() > 11
        && bytes[..10].iter().enumerate().all(|(i, b)| if i == 4 || i == 7 { *b == b'-' } else { b.is_ascii_digit() })
        && bytes[10] == b'-';
    if !dated {
        bail!("the post file name `{file_name}` does not start with YYYY-MM-DD-");
    }
    Ok(stem[11..].to_owned())
}

fn read_source(path: &Path) -> Result<String> {
    let source = fs::read_to_string(path).with_context(|| format!("reading {}", path.display()))?;
    Ok(source.replace("\r\n", "\n"))
}

/// Liquid first, as Jekyll did, then the Octopress code fences, then what kramdown read
/// differently from CommonMark: `$$` math and stray closing tags. The owner's addresses go.
pub fn convert_body(body: &str) -> Result<String> {
    let markdown = fences::convert(&liquid::convert(body)?)?;
    drop_owner_addresses(&math::escape_stray_closing_tags(&math::convert(&markdown)))
}

/// The new site publishes no email address of the owner's. A few code samples signed with one;
/// the name stays, the address goes, and the PHP sample sends from example.com instead.
pub fn drop_owner_addresses(text: &str) -> Result<String> {
    let mut out = String::with_capacity(text.len());
    for line in text.split_inclusive('\n') {
        if line.trim() == "#Email: i@leons.im" {
            continue;
        }
        out.push_str(line);
    }
    let out = out
        .replace(" <i@leons.im>", "")
        .replace("(i@leons.im)", "")
        .replace("\"test@leons.im\"", "\"test@example.com\"");
    if let Some(at) = out.find("@leons.im") {
        let start = out[..at].rfind(char::is_whitespace).map_or(0, |i| i + 1);
        bail!("an address at leons.im is left: {:?}", &out[start..(at + 9).min(out.len())]);
    }
    Ok(out)
}

fn post_document(fm: &FrontMatter, slug: &str, body: &str) -> Result<String> {
    let date = fm.date.context("a post without a date")?;
    let mut out = String::from("+++\n");
    out.push_str(&toml_line("title", fm.title.as_str()));
    out.push_str(&toml_line("slug", slug));
    out.push_str(&toml_line("date", toml_datetime(date)));
    if !fm.categories.is_empty() {
        out.push_str("\n[taxonomies]\n");
        out.push_str(&toml_line("topics", toml_strings(&fm.categories)));
    }
    out.push_str("\n[extra]\n");
    out.push_str(&toml_line("comments", fm.comments));
    if !fm.tags.is_empty() {
        out.push_str(&toml_line("tags", toml_strings(&fm.tags)));
    }
    if !fm.post_format.is_empty() {
        out.push_str(&toml_line("post_format", toml_strings(&fm.post_format)));
    }
    if let Some(id) = fm.wordpress_id {
        out.push_str(&toml_line("wordpress_id", id));
    }
    out.push_str("+++\n");
    out.push_str(body);
    Ok(out)
}

pub struct ConvertedPage {
    pub draft: bool,
    pub text: String,
}

pub fn convert_page(path: &Path, url_path: &str) -> Result<ConvertedPage> {
    let source = read_source(path)?;
    let (yaml, body) = frontmatter::split(&source)?;
    let fm = frontmatter::parse(yaml)?;
    ensure!(fm.layout == Layout::Page, "a page with layout `post`");
    ensure!(fm.categories.is_empty() && fm.tags.is_empty() && fm.post_format.is_empty(), "post-only keys on a page");
    // A page's URL comes from its file path; WordPress left slugs that only repeat it.
    if let Some(slug) = &fm.slug {
        ensure!(url_path.rsplit('/').next() == Some(slug.as_str()), "page slug `{slug}` differs from its path");
    }
    let mut out = String::from("+++\n");
    out.push_str(&toml_line("title", fm.title.as_str()));
    out.push_str(&toml_line("path", url_path));
    if let Some(date) = fm.date {
        out.push_str(&toml_line("date", toml_datetime(date)));
    }
    if !fm.published {
        out.push_str(&toml_line("draft", true));
    }
    // Only posts were in the Jekyll feeds.
    out.push_str(&toml_line("include_in_feeds", false));
    out.push_str("\n[extra]\n");
    out.push_str(&toml_line("comments", fm.comments));
    if let Some(sharing) = fm.sharing {
        out.push_str(&toml_line("sharing", sharing));
    }
    if let Some(footer) = fm.footer {
        out.push_str(&toml_line("footer", footer));
    }
    if let Some(id) = fm.wordpress_id {
        out.push_str(&toml_line("wordpress_id", id));
    }
    out.push_str("+++\n");
    out.push_str(&convert_body(body)?);
    Ok(ConvertedPage { draft: !fm.published, text: out })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn temp_file(name: &str, text: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("jekyll2zola-test-{}-{name}", std::process::id()));
        fs::create_dir_all(&dir).unwrap();
        let path = dir.join(name);
        fs::write(&path, text).unwrap();
        path
    }

    #[test]
    fn post_slugs_come_from_the_file_name() {
        assert_eq!(post_file_slug("2011-02-19-how-to-use-__int64.markdown").unwrap(), "how-to-use-__int64");
        assert!(post_file_slug("about.markdown").is_err());
        assert!(post_file_slug("2011-02-19.markdown").is_err());
    }

    #[test]
    fn page_paths_follow_jekyll_pretty_urls() {
        assert_eq!(page_url_path(Path::new("about/index.markdown")).unwrap(), "about");
        assert_eq!(page_url_path(Path::new("portfolio/soj/index.markdown")).unwrap(), "portfolio/soj");
        assert_eq!(
            page_url_path(Path::new("bookmarks/classic-of-poetry/11.markdown")).unwrap(),
            "bookmarks/classic-of-poetry/11"
        );
    }

    #[test]
    fn a_post_keeps_its_date_slug_and_categories() {
        let path = temp_file(
            "2011-03-01-1129-channel-allocation.markdown",
            "---\ncomments: true\ndate: 2011-03-01 14:50:44\nlayout: post\nslug: poj-1129-channel-allocation\n\
             title: POJ 1129 \"Channel\" Allocation\nwordpress_id: 357\ncategories:\n- Problems\ntags:\n- POJ\n---\n\
             Text $$ x_1 $$.\r\n<!--more-->\n",
        );
        let post = convert_post(&path).unwrap();
        assert_eq!(post.slug, "poj-1129-channel-allocation");
        assert_eq!(
            post.text,
            "+++\ntitle = 'POJ 1129 \"Channel\" Allocation'\nslug = \"poj-1129-channel-allocation\"\n\
             date = 2011-03-01T14:50:44Z\n\n[taxonomies]\ntopics = [\"Problems\"]\n\n[extra]\ncomments = true\n\
             tags = [\"POJ\"]\nwordpress_id = 357\n+++\nText \\\\(x\\_1\\\\).\n<!--more-->\n"
        );
        let front: toml::Table = post.text.split("+++").nth(1).unwrap().parse().unwrap();
        assert_eq!(front["title"].as_str(), Some("POJ 1129 \"Channel\" Allocation"));
    }

    #[test]
    fn a_post_without_a_slug_uses_its_file_name() {
        let path = temp_file(
            "2013-05-07-segment-tree.markdown",
            "---\nlayout: post\ntitle: T\ndate: 2013-05-07 00:26\n---\nx\n",
        );
        let post = convert_post(&path).unwrap();
        assert_eq!(post.slug, "segment-tree");
        assert!(post.text.contains("date = 2013-05-07T00:26:00Z\n"));
        assert!(!post.text.contains("[taxonomies]"));
    }

    #[test]
    fn an_unpublished_page_becomes_a_draft() {
        let path = temp_file(
            "index.markdown",
            "---\ncomments: true\ndate: 2011-02-14 22:45:07\nlayout: page\npublished: false\nslug: map-viewer\ntitle: Map Viewer\n---\nBody\n",
        );
        let page = convert_page(&path, "portfolio/map-viewer").unwrap();
        assert!(page.draft);
        assert_eq!(
            page.text,
            "+++\ntitle = \"Map Viewer\"\npath = \"portfolio/map-viewer\"\ndate = 2011-02-14T22:45:07Z\ndraft = true\n\
             include_in_feeds = false\n\n[extra]\ncomments = true\n+++\nBody\n"
        );
    }

    #[test]
    fn the_owners_addresses_are_dropped_and_names_kept() {
        let body = "#Author: Leon\n#Email: i@leons.im\n# Created by Leon <i@leons.im> in 2012\n\
                    Modified by Leon(i@leons.im)\n--with-compiledby=\"Leon <i@leons.im>\"\n$sender = \"test@leons.im\";\n";
        assert_eq!(
            drop_owner_addresses(body).unwrap(),
            "#Author: Leon\n# Created by Leon in 2012\nModified by Leon\n--with-compiledby=\"Leon\"\n\
             $sender = \"test@example.com\";\n"
        );
    }

    #[test]
    fn any_other_leons_im_address_is_an_error() {
        assert!(drop_owner_addresses("write to hello@leons.im\n").is_err());
        assert_eq!(drop_owner_addresses("git@github.com:x/y.git\n").unwrap(), "git@github.com:x/y.git\n");
    }

    #[test]
    fn a_page_slug_that_disagrees_with_its_path_is_an_error() {
        let path = temp_file("other.markdown", "---\nlayout: page\nslug: elsewhere\ntitle: T\n---\nx\n");
        assert!(convert_page(&path, "portfolio/soj").is_err());
    }
}
