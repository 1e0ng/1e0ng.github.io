# leons.im: Jekyll to Zola

The blog now builds with [Zola](https://www.getzola.org) 0.23.6, a static site generator in Rust, instead of
Jekyll (Ruby). Everything is on the `zola` branch; the live site still comes from Jekyll on `source`. Switching is
the owner's call, from the screenshots below.

Nothing needed a generator of our own: Zola does every page type, feed and URL the Jekyll site had. Where Zola
works differently, the templates or the converter make up for it (see [Zola's limits](#zolas-limits)).

## Screenshots

Each image is one page, the live Jekyll site on the **left** and the Zola build on the **right**, at 1280 px wide.
The Octopress theme has no dark mode, so there is one set.

| Page | Screenshot |
|---|---|
| Home | [home.jpg](screenshots/home.jpg) |
| A long post with code | [post-with-code.jpg](screenshots/post-with-code.jpg) |
| A post with images | [post-with-images.jpg](screenshots/post-with-images.jpg) |
| Archives | [archives.jpg](screenshots/archives.jpg) |
| About (MathJax, comments) | [about.jpg](screenshots/about.jpg) |

Made with `tools/jekyll2zola`: `serve` serves the Zola build on 127.0.0.1, `shots` drives chrome-headless-shell
(Chrome for Testing) and puts each pair side by side.

## URLs

`jekyll2zola urls` compares the file tree of the Jekyll build (Jekyll 4.3.4 with the repository's Gemfile.lock,
at source b7e36908, the deployed commit) with the Zola build. GitHub Pages serves a file at its path and a
directory's `index.html` at the directory, so the same files at the same paths are the same URLs.

| URLs | old site | new site, same path | only on the new site |
|---|---:|---:|---:|
| 404 page | 1 | 1 | 0 |
| MathJax files | 32054 | 32054 | 0 |
| category feeds (/topics/&lt;name&gt;/atom.xml) | 46 | 46 | 46 |
| category pages (/topics/&lt;name&gt;/) | 46 | 46 | 1 |
| home page | 1 | 1 | 0 |
| home page, older pages (/posts/N/) | 6 | 6 | 1 |
| images and uploads | 11 | 11 | 0 |
| other static files (CSS, JS, fonts, favicon, …) | 33 | 33 | 0 |
| pages (archives, about, portfolio, bookmarks) | 51 | 51 | 0 |
| posts (/posts/&lt;slug&gt;/) | 130 | 130 | 0 |
| site feeds (/atom.xml, /feed.xml) | 2 | 2 | 0 |
| sitemap.xml, robots.txt | 2 | 2 | 0 |
| **all** | **32383** | **32383** | **48** |

- **All 32,383 old URLs exist on the new site at the same path**, none of them as a redirect.
- The list is the live site's: with `--live https://leons.im`, all 457 old URLs fetched (every one but the MathJax
  files, and every 250th MathJax file) answered 200.
- New only: `/posts/1/` (Zola's redirect to `/`), `/topics/` (a list of the categories) and a second feed per
  category, `/topics/<name>/feed.xml`.
- Feed entry IDs are unchanged, so feed readers won't show old posts as new: `/atom.xml` (20 entries),
  `/feed.xml` (10) and all 46 `/topics/<name>/atom.xml` (5 each) have the same `<id>`s as before.

## Content

`jekyll2zola compare` compares the visible text of every page, old and new (tags removed, whitespace ignored,
code line numbers left out): **206 of 235 pages read the same**. The other 29 differ where the Jekyll site
was broken:

- **25 posts with Octopress-style titled code blocks** (```` ``` cpp POJ 2002 Squares ````). Since the 2025 move to
  Jekyll, kramdown printed them as raw text, and lines like `#include <iostream>` vanished as HTML tags. They are
  code blocks again, with the title in Octopress's grey caption bar: a-simple-implementation-of-solving-sudoku,
  binary-search-tree-template, check-if-a-string-contains-chinese-characters, get-the-title-of-a-website-in-c,
  how-to-record-time-in-c, how-to-redirect-to-a-new-page, how-to-test-if-a-host-is-active, how-to-use-pair-in-stl,
  how-to-use-sort-in-stl, my-emacs-configure-file, my-first-keygen, poj-1129-channel-allocation,
  poj-1190-birthday-cake-report, poj-1260-pearls-report, poj-1838-banana-report, poj-1990-moofest-report,
  poj-2001-shortest-prefixes-report, poj-2002-squares, poj-2104-k-th-number-report, poj-2184-cow-exhibition,
  poj-2231-moo-volume, poj-2418-hardwood-species, replace-all-strings-in-a-file,
  replace-strings-for-files-in-a-folder, rotate-lena-30-degree-with-opencv.
- **poj-1009-edge-detection-report**: `max { |a - d|, |d - f| }` keeps its bars, which kramdown made table cells
  of; its titled code block renders too.
- **write-latex-with-octopress-mathjax**: the code spans `` `$$` `` read as code; kramdown paired the dollars
  across them.
- **portfolio/nsis-plugin-litefirewall**: `### Examples` is a heading; kramdown printed the hashes.
- **resolve-error-version-number-does-not-start-with-digit**: its numbered list (list numbers on lines of their
  own, code fences indented with tabs) was broken on the Jekyll site and is broken differently now. Not fixed.

## Visible differences

- Footer: "Powered by: Zola, GitHub Pages, previously powered by Jekyll and Octopress and hosted on Linode."
- Code colours: Zola's highlighter (giallo) with its Solarized Light theme, not rouge's tokens with Octopress's
  Solarized CSS. Same cream box, border and right-aligned line numbers; some tokens take other colours.
- The 26 titled code blocks above render as code with a caption, and the lists of
  automatically-mount-an-amazon-ebs-volume keep their code inside them.
- Footnotes (one post) sit at the bottom as before, in Zola's markup.

Kept as they are today, on purpose, so the switch changes nothing else; each is a small template change later:
no dates on posts or the home page, category names unlinked and run together ("AlgorithmCPP"), quotes as an
unstyled block, MathJax 2 from `/mathjax/`, the Google Analytics (Universal Analytics) snippet, the tag cloud
links without a trailing slash.

Not visible: the RSS icon and the feed `<link>` now point at `/atom.xml` (their link was empty); the meta
description is the post's opening text (it was the title and "| Comments"); the feeds name Zola as generator
and give the newest post's date as `<updated>`; `sitemap.xml` lists the posts and pages but no longer MathJax's
21 test pages or `/uploads/Liang-Airbnb.pdf`, which are still served.

Already broken on the live site, and the same on the new one: every post image under `/uploads/20xx-…` and
`/static/` (the files never came over from the WordPress/Octopress years; 404 today) and the Classic of Poetry
index's links (`11.html`, …; the pages are at `11/`).

## No email addresses

The feeds and templates name the author ("Liang Sun") without an address. The converter also drops the owner's
address from five old code samples (the name stays) and makes a PHP sample send from `test@example.com`.
What remains is not the owner's: `git@github.com` remotes, `test@test.com`-style samples, and the font authors'
contacts in MathJax's licence files. The address is still in those five posts on the live Jekyll site until the
switch, and in this public repository's history.

## The converter

`tools/jekyll2zola` (Rust, 59 unit tests: `cargo test`), formatted with rustfmt as the root's `rustfmt.toml` sets it
(`cargo fmt --all` before a commit; `.git-blame-ignore-revs` lists the commit that only formatted it), with no compiler
or clippy warning (`cargo clippy --locked --workspace --all-targets --no-deps -- -D warnings` before a commit too). It
was run once, on source b7e36908:

```
cargo run --release --manifest-path tools/jekyll2zola/Cargo.toml -- convert --jekyll <jekyll checkout> --content content
```

- Front matter, YAML to TOML. Every key is handled, or the conversion stops: title; date, in UTC (dates without
  an offset are UTC, as on GitHub's runners); slug (the front matter's, else the file name's, kept exactly, so
  `how-to-use-__int64` keeps its underscores); categories to `topics`; comments; tags, `wordpress_id` and
  `post_format` kept in `[extra]`. The four `published: false` portfolio pages are drafts and stay unpublished.
- Liquid: `{% highlight lang [linenos] %}` to a fenced block (`jsp` highlighted as Java: giallo has no JSP);
  `{% quote %}` to the same `<div class="quote">` the jekyll_quote gem printed; `{% img %}` as Octopress printed it;
  `{% raw %}`; `{{ root_url }}`, which printed nothing inside a post. Any other tag or expression stops it.
  `include`, `codeblock`, `gist`, `video` and `pullquote` appear in no post.
- What kramdown read differently from CommonMark: `$$...$$` becomes the `\(...\)` or `\[...\]` kramdown printed
  for MathJax, escaped so the TeX reaches the page intact; a closing tag with no opening one ("before `</body>`
  tag") stays text; a code fence indented into a list item takes its code lines with it; Octopress titled
  fences become `lang,name=Title`.
- `urls`, `compare`, `serve` and `shots` are the checks and screenshots above.

## Deploying

`.github/workflows/zola.yml` builds every push and pull request: Zola 0.23.6 comes from
`taiki-e/install-action` pinned by commit, which checks the release archive against its SHA-256
(x86_64 musl: `7d77a4220a4f699cba2fc0e0c7859f780e887e269159ad4fab90e11ea16c906f`) and has no fallback; the build's
only `run:` is `zola build`. It deploys to Pages only from `source`, which the `github-pages` environment also
enforces. The `zola` branch's run built in 16 s and skipped the deploy. A job of its own, `rust`, checks the
converter's formatting (`cargo fmt --all --check`) and its warnings (`cargo clippy … -- -D warnings`, every target),
with the runner image's Rust, and fails a push that isn't formatted or has a warning; it holds nothing up, so the site
still builds and deploys.

Pages is already deployed by Actions, with leons.im as its custom domain, so the switch is one merge of `zola`
into `source`: it removes the Jekyll workflow and the Zola workflow deploys. Reverting that merge brings Jekyll
back. To preview: `zola serve` with Zola 0.23.6 installed.

## Zola's limits

None that mattered. Small ones, worked around:

- One `feed_limit` for all feeds: the templates cut each feed to its old length (20, 10, 5 per category).
- A taxonomy gets every feed file name, hence the extra `/topics/<name>/feed.xml`.
- Zola compiles Sass without Compass: `sass/stylesheets/_compass.scss` stands in for the mixins Octopress used,
  and `inline-image()` links the image instead of embedding it.
- Content is Tera since 0.23: `skip_content_templating` keeps the posts, some of which show Liquid or Jinja code,
  as plain Markdown.
