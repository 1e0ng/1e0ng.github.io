//! URL parity: every file the Jekyll build wrote must exist at the same path in the Zola build,
//! as a real page rather than a redirect. GitHub Pages serves a path's file as is and a
//! directory's `index.html` at the directory URL, so equal file trees mean equal URLs.

use anyhow::{Context, Result, bail};
use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::Path;
use std::time::Duration;

pub fn run(old: &Path, new: &Path, live: Option<&str>) -> Result<()> {
    let old_files = files(old)?;
    let new_files = files(new)?;

    let mut classes: BTreeMap<&str, [usize; 3]> = BTreeMap::new();
    let mut missing = Vec::new();
    let mut redirected = Vec::new();
    for path in &old_files {
        let counts = classes.entry(classify(path)).or_default();
        counts[0] += 1;
        if !new_files.contains(path) {
            missing.push(path.as_str());
        } else if is_redirect(&new.join(path))? {
            redirected.push(path.as_str());
        } else {
            counts[1] += 1;
        }
    }
    for path in new_files.difference(&old_files) {
        classes.entry(classify(path)).or_default()[2] += 1;
    }

    println!("| URLs | old site | new site, same path | only on the new site |");
    println!("|---|---:|---:|---:|");
    let mut totals = [0; 3];
    for (class, counts) in &classes {
        println!("| {class} | {} | {} | {} |", counts[0], counts[1], counts[2]);
        for (total, count) in totals.iter_mut().zip(counts) {
            *total += count;
        }
    }
    println!("| **all** | **{}** | **{}** | **{}** |", totals[0], totals[1], totals[2]);
    println!();
    println!("Only on the new site:");
    for path in new_files.difference(&old_files).filter(|p| !p.starts_with("mathjax/")) {
        println!("- `{}`", url_of(path));
    }

    if let Some(base) = live {
        check_live(base, &old_files)?;
    }

    if !missing.is_empty() || !redirected.is_empty() {
        for path in &missing {
            eprintln!("missing on the new site: {}", url_of(path));
        }
        for path in &redirected {
            eprintln!("only a redirect on the new site: {}", url_of(path));
        }
        bail!("{} old URLs are missing and {} are only redirects", missing.len(), redirected.len());
    }
    println!();
    println!("Every one of the {} old URLs exists on the new site at the same path.", old_files.len());
    Ok(())
}

/// All files under `root`, as `/`-separated relative paths.
fn files(root: &Path) -> Result<BTreeSet<String>> {
    let mut set = BTreeSet::new();
    for entry in walkdir::WalkDir::new(root) {
        let entry = entry?;
        if entry.file_type().is_file() {
            let relative = entry.path().strip_prefix(root)?;
            let text = relative.to_str().with_context(|| format!("non-UTF-8 path {}", relative.display()))?;
            set.insert(text.replace('\\', "/"));
        }
    }
    if set.is_empty() {
        bail!("{} holds no files", root.display());
    }
    Ok(set)
}

/// The URL GitHub Pages serves a file at.
pub fn url_of(path: &str) -> String {
    match path.strip_suffix("index.html") {
        Some(dir) if dir.is_empty() || dir.ends_with('/') => format!("/{dir}"),
        _ => format!("/{path}"),
    }
}

pub fn classify(path: &str) -> &'static str {
    let parts: Vec<&str> = path.split('/').collect();
    match parts.as_slice() {
        ["index.html"] => "home page",
        ["posts", n, "index.html"] if n.chars().all(|c| c.is_ascii_digit()) => "home page, older pages (/posts/N/)",
        ["posts", _, "index.html"] => "posts (/posts/<slug>/)",
        ["topics", "index.html"] => "category pages (/topics/<name>/)",
        ["topics", _, "index.html"] => "category pages (/topics/<name>/)",
        ["topics", ..] => "category feeds (/topics/<name>/atom.xml)",
        ["atom.xml"] | ["feed.xml"] => "site feeds (/atom.xml, /feed.xml)",
        ["sitemap.xml"] | ["robots.txt"] => "sitemap.xml, robots.txt",
        ["404.html"] => "404 page",
        ["archives" | "about" | "bookmarks" | "portfolio", ..] if path.ends_with(".html") => {
            "pages (archives, about, portfolio, bookmarks)"
        }
        ["mathjax", ..] => "MathJax files",
        ["images" | "uploads", ..] => "images and uploads",
        _ => "other static files (CSS, JS, fonts, favicon, …)",
    }
}

/// Zola writes an alias as a page that only redirects.
fn is_redirect(path: &Path) -> Result<bool> {
    if path.extension().and_then(|e| e.to_str()) != Some("html") {
        return Ok(false);
    }
    let text = fs::read_to_string(path).with_context(|| format!("reading {}", path.display()))?;
    Ok(text.len() < 2000 && text.contains("http-equiv=\"refresh\""))
}

/// Fetches every old URL from the live site, except that only every 250th MathJax file is
/// fetched (there are 32,000 of them).
fn check_live(base: &str, old_files: &BTreeSet<String>) -> Result<()> {
    let config = ureq::Agent::config_builder()
        .timeout_global(Some(Duration::from_secs(30)))
        .http_status_as_error(false)
        .tls_config(ureq::tls::TlsConfig::builder().provider(ureq::tls::TlsProvider::NativeTls).build())
        .build();
    let agent = ureq::Agent::new_with_config(config);
    let mut checked = 0;
    let mut failed = Vec::new();
    for (i, path) in old_files.iter().enumerate() {
        if path.starts_with("mathjax/") && i % 250 != 0 {
            continue;
        }
        let url = format!("{}{}", base.trim_end_matches('/'), url_of(path));
        let status = match agent.head(&url).call() {
            Ok(response) => response.status().as_u16(),
            Err(e) => bail!("fetching {url}: {e}"),
        };
        checked += 1;
        if status != 200 {
            failed.push(format!("{status} {url}"));
        }
    }
    println!();
    println!("Live check against {base}: {} of {checked} old URLs answered 200.", checked - failed.len());
    for line in &failed {
        println!("- {line}");
    }
    if !failed.is_empty() {
        bail!("{} old URLs did not answer 200 on {base}", failed.len());
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn urls_follow_github_pages() {
        assert_eq!(url_of("index.html"), "/");
        assert_eq!(url_of("posts/foo/index.html"), "/posts/foo/");
        assert_eq!(url_of("404.html"), "/404.html");
        assert_eq!(url_of("atom.xml"), "/atom.xml");
        assert_eq!(url_of("bookmarks/classic-of-poetry/trans.py"), "/bookmarks/classic-of-poetry/trans.py");
    }

    #[test]
    fn classes_separate_posts_from_pagination_and_pages() {
        assert_eq!(classify("posts/7/index.html"), "home page, older pages (/posts/N/)");
        assert_eq!(classify("posts/a-post/index.html"), "posts (/posts/<slug>/)");
        assert_eq!(classify("topics/web/atom.xml"), "category feeds (/topics/<name>/atom.xml)");
        assert_eq!(classify("portfolio/soj/index.html"), "pages (archives, about, portfolio, bookmarks)");
        assert_eq!(classify("bookmarks/classic-of-poetry/trans.py"), "other static files (CSS, JS, fonts, favicon, …)");
        assert_eq!(classify("mathjax/MathJax.js"), "MathJax files");
    }

    #[test]
    fn only_small_refresh_pages_are_redirects() {
        let dir = std::env::temp_dir().join(format!("jekyll2zola-urls-{}", std::process::id()));
        fs::create_dir_all(&dir).unwrap();
        let redirect = dir.join("r.html");
        fs::write(&redirect, "<!doctype html><meta http-equiv=\"refresh\" content=\"0; url=/\">").unwrap();
        let page = dir.join("p.html");
        fs::write(&page, "<html><body>post</body></html>").unwrap();
        assert!(is_redirect(&redirect).unwrap());
        assert!(!is_redirect(&page).unwrap());
        assert!(!is_redirect(&dir.join("x.xml")).unwrap());
    }
}
