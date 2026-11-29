use std::path::{Path, PathBuf};

use anyhow::{Context, Result};

pub const SNIPPET_EXTENSION: &str = "snippet";
pub const OUTPUT_EXTENSION: &str = "gen.html";

pub struct Target<'a> {
    path: &'a Path,
    target_dir: PathBuf,
}

impl<'a> Target<'a> {
    pub fn new<'b>(path: &'a Path, target_dir: &'b Path) -> Self {
        Self {
            path,
            target_dir: target_dir.to_path_buf(),
        }
    }

    pub fn path(&self) -> &Path {
        self.path
    }

    pub fn relative_path(&self) -> &Path {
        self.path
            .strip_prefix(&self.target_dir)
            .unwrap_or(self.path)
    }

    pub fn output_path(&self) -> PathBuf {
        self.path.with_extension(OUTPUT_EXTENSION)
    }

    pub fn output_relative_path(&self) -> PathBuf {
        let output_path = self.output_path();
        output_path
            .strip_prefix(&self.target_dir)
            .map(|p| p.to_path_buf())
            .unwrap_or(output_path)
    }

    pub fn write_html(&self, html: &str) -> Result<()> {
        let out_path = self.output_path();
        std::fs::write(&out_path, html)
            .with_context(|| format!("Failed to write HTML file: {}", out_path.display()))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_output_path() {
        let path = Path::new("/content/posts/example.snippet");
        let target = Target::new(path, Path::new("/content"));
        assert_eq!(
            target.output_path(),
            PathBuf::from("/content/posts/example.gen.html")
        );
    }

    #[test]
    fn test_relative_path() {
        let path = Path::new("/content/posts/example.snippet");
        let target = Target::new(path, Path::new("/content"));
        assert_eq!(target.relative_path(), Path::new("posts/example.snippet"));
    }

    #[test]
    fn test_output_relative_path() {
        let path = Path::new("/content/posts/example.snippet");
        let target = Target::new(path, Path::new("/content"));
        assert_eq!(
            target.output_relative_path(),
            PathBuf::from("posts/example.gen.html")
        );
    }
}
