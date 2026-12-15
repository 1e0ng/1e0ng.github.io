//! Screenshots of the same pages on the old and the new site, each pair composed side by side
//! (old on the left, new on the right) into one JPEG for review.
//!
//! The browser is chrome-headless-shell from Chrome for Testing; full Chrome's headless mode
//! needs a window server. The page height is fixed per page, long enough to show what matters.

use anyhow::{Context, Result, bail};
use image::{ImageReader, Rgb, RgbImage, imageops};
use std::path::Path;
use std::process::Command;

/// (file name, URL path, viewport height)
pub const PAGES: &[(&str, &str, u32)] = &[
    ("home", "/", 3200),
    ("post-with-code", "/posts/understanding-pythons-metaclass/", 6400),
    ("post-with-images", "/posts/three-days-in-california/", 3600),
    ("archives", "/archives/", 3000),
    ("about", "/about/", 1500),
];

const WIDTH: u32 = 1280;
const GAP: u32 = 24;

pub fn run(chrome: &Path, old: &str, new: &str, out: &Path) -> Result<()> {
    std::fs::create_dir_all(out)?;
    let scratch = std::env::temp_dir().join(format!("jekyll2zola-shots-{}", std::process::id()));
    std::fs::create_dir_all(&scratch)?;
    for (name, path, height) in PAGES {
        let old_png = scratch.join(format!("{name}-old.png"));
        let new_png = scratch.join(format!("{name}-new.png"));
        screenshot(chrome, &format!("{}{path}", old.trim_end_matches('/')), *height, &old_png)?;
        screenshot(chrome, &format!("{}{path}", new.trim_end_matches('/')), *height, &new_png)?;
        let pair = side_by_side(&load(&old_png)?, &load(&new_png)?);
        let target = out.join(format!("{name}.jpg"));
        pair.save(&target).with_context(|| format!("writing {}", target.display()))?;
        println!("{}", target.display());
    }
    Ok(())
}

fn screenshot(chrome: &Path, url: &str, height: u32, target: &Path) -> Result<()> {
    let status = Command::new(chrome)
        .arg("--hide-scrollbars")
        .arg(format!("--window-size={WIDTH},{height}"))
        .arg("--virtual-time-budget=20000")
        .arg(format!("--screenshot={}", target.display()))
        .arg(url)
        .status()
        .with_context(|| format!("starting {}", chrome.display()))?;
    if !status.success() || !target.is_file() {
        bail!("no screenshot of {url} ({status})");
    }
    Ok(())
}

fn load(path: &Path) -> Result<RgbImage> {
    Ok(ImageReader::open(path)?.decode().with_context(|| format!("decoding {}", path.display()))?.to_rgb8())
}

/// Two images next to each other on a grey background, tops aligned.
pub fn side_by_side(left: &RgbImage, right: &RgbImage) -> RgbImage {
    let width = left.width() + GAP + right.width();
    let height = left.height().max(right.height());
    let mut canvas = RgbImage::from_pixel(width, height, Rgb([128, 128, 128]));
    imageops::replace(&mut canvas, left, 0, 0);
    imageops::replace(&mut canvas, right, i64::from(left.width() + GAP), 0);
    canvas
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pairs_sit_side_by_side_with_a_grey_gap() {
        let left = RgbImage::from_pixel(3, 2, Rgb([255, 0, 0]));
        let right = RgbImage::from_pixel(2, 4, Rgb([0, 0, 255]));
        let pair = side_by_side(&left, &right);
        assert_eq!((pair.width(), pair.height()), (3 + GAP + 2, 4));
        assert_eq!(pair.get_pixel(0, 0), &Rgb([255, 0, 0]));
        assert_eq!(pair.get_pixel(0, 3), &Rgb([128, 128, 128]));
        assert_eq!(pair.get_pixel(3, 0), &Rgb([128, 128, 128]));
        assert_eq!(pair.get_pixel(3 + GAP, 3), &Rgb([0, 0, 255]));
    }

    #[test]
    fn every_page_is_a_root_relative_path() {
        assert!(PAGES.iter().all(|(_, path, height)| path.starts_with('/') && *height >= 1000));
    }
}
