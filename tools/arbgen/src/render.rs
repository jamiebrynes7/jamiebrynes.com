use anyhow::{Context, Result};
use arborium::Highlighter;

use crate::icon::lang_icon;
use crate::line_numbers::wrap_lines_with_numbers;

pub struct Renderer {
    highlighter: Highlighter,
}

const CLIPBOARD_ICON: &str = r#"<svg xmlns="http://www.w3.org/2000/svg" width="16" height="16" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><rect x="9" y="9" width="13" height="13" rx="2" ry="2"></rect><path d="M5 15H4a2 2 0 0 1-2-2V4a2 2 0 0 1 2-2h9a2 2 0 0 1 2 2v1"></path></svg>"#;

impl Renderer {
    pub fn new() -> Self {
        Self {
            highlighter: Highlighter::new(),
        }
    }

    pub fn render(&self, lang: &str, code: &str) -> Result<String> {
        let html = if lang == "plain" {
            // Skip arborium for plain text; just HTML-escape the raw content.
            code.replace('&', "&amp;")
                .replace('<', "&lt;")
                .replace('>', "&gt;")
                .replace("{{", "&#123;&#123;")
        } else {
            let mut hl = self.highlighter.fork();
            let html = hl
                .highlight(lang, code)
                .with_context(|| format!("Failed to highlight code with language '{}'", lang))?;

            // Escape `{{` so Hugo doesn't interpret it as a shortcode or template delimiter
            // when this HTML is included in a content page via the include-html shortcode.
            html.replace("{{", "&#123;&#123;")
        };

        let wrapped = wrap_lines_with_numbers(&html);
        let icon = lang_icon(lang);

        let formatted = format!(
            r#"<div class="arbgen-code not-prose" data-code-lang="{lang}"><div class="arbgen-code-toolbar"><span class="arbgen-code-lang">{icon} {lang}</span><button class="copy-button" aria-label="Copy code to clipboard" title="Copy">{CLIPBOARD_ICON}</button></div><pre><code>{wrapped}</code></pre></div>"#,
        );

        Ok(formatted)
    }
}
