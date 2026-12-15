//! The one-off migration of leons.im from Jekyll to Zola, and the checks that prove it.
//!
//! * `convert`  — the Jekyll posts and pages into Zola content (see `site.rs`).
//! * `urls`     — every file of the Jekyll build must exist at the same path in the Zola build.
//! * `compare`  — the text of every post, old against new.
//! * `serve`    — a static file server for a built site, to screenshot it.
//! * `shots`    — screenshots of the old and new site, composed side by side.

mod compare;
mod fences;
mod frontmatter;
mod liquid;
mod math;
mod serve;
mod shots;
mod site;
mod urls;

use anyhow::Result;
use clap::{Parser, Subcommand};
use std::path::PathBuf;

#[derive(Parser)]
#[command(about = "Migrate leons.im from Jekyll to Zola and check the result")]
struct Cli {
    #[command(subcommand)]
    command: Command,
}

#[derive(Subcommand)]
enum Command {
    /// Convert `_posts` and the page directories of a Jekyll checkout into Zola content.
    Convert {
        /// The Jekyll site's source directory.
        #[arg(long)]
        jekyll: PathBuf,
        /// The Zola `content` directory to write into.
        #[arg(long)]
        content: PathBuf,
    },
    /// Check that every file of the Jekyll build exists at the same path in the Zola build.
    Urls {
        /// The Jekyll build (`_site`).
        #[arg(long)]
        old: PathBuf,
        /// The Zola build (`public`).
        #[arg(long)]
        new: PathBuf,
        /// Also fetch every old URL (and a sample of the MathJax files) from this live site.
        #[arg(long)]
        live: Option<String>,
    },
    /// Compare the visible text of every post between the Jekyll and the Zola build.
    Compare {
        #[arg(long)]
        old: PathBuf,
        #[arg(long)]
        new: PathBuf,
    },
    /// Serve a built site over HTTP on 127.0.0.1.
    Serve {
        #[arg(long)]
        dir: PathBuf,
        #[arg(long, default_value_t = 8111)]
        port: u16,
    },
    /// Screenshot pages of the old and the new site and put each pair side by side.
    Shots {
        /// chrome-headless-shell (Chrome for Testing).
        #[arg(long)]
        chrome: PathBuf,
        /// Base URL of the old site, e.g. https://leons.im
        #[arg(long)]
        old: String,
        /// Base URL of the new site, e.g. http://127.0.0.1:8111
        #[arg(long)]
        new: String,
        /// Directory for the PNG files.
        #[arg(long)]
        out: PathBuf,
    },
}

fn main() -> Result<()> {
    match Cli::parse().command {
        Command::Convert { jekyll, content } => {
            let report = site::convert_site(&jekyll, &content)?;
            println!("converted {} posts and {} pages ({} of them drafts)", report.posts, report.pages, report.drafts);
        }
        Command::Urls { old, new, live } => urls::run(&old, &new, live.as_deref())?,
        Command::Compare { old, new } => compare::run(&old, &new)?,
        Command::Serve { dir, port } => serve::run(&dir, port)?,
        Command::Shots { chrome, old, new, out } => shots::run(&chrome, &old, &new, &out)?,
    }
    Ok(())
}
