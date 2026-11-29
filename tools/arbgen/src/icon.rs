const FALLBACK_ICON: &str = r#"<svg xmlns="http://www.w3.org/2000/svg" width="16" height="16" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M14 2H6a2 2 0 0 0-2 2v16a2 2 0 0 0 2 2h12a2 2 0 0 0 2-2V8z"></path><polyline points="14 2 14 8 20 8"></polyline><line x1="16" y1="13" x2="8" y2="13"></line><line x1="16" y1="17" x2="8" y2="17"></line><polyline points="10 9 9 9 8 9"></polyline></svg>"#;

pub(crate) fn lang_icon(lang: &str) -> String {
    let slug = match lang {
        "js" => "javascript",
        "ts" => "typescript",
        "rs" => "rust",
        _ => lang,
    };

    if let Some(icon) = simpleicons_rs::slug(slug) {
        let color = match slug {
            "rust" => "#D34516",
            _ => "",
        };
        let color = if color.is_empty() {
            format!("#{}", icon.hex)
        } else {
            color.to_string()
        };
        icon.svg.replacen(
            "<svg ",
            &format!(r#"<svg width="16" height="16" fill="{color}" "#),
            1,
        )
    } else {
        FALLBACK_ICON.to_string()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_known_alias_returns_svg() {
        let icon = lang_icon("js");
        assert!(
            icon.contains("<svg"),
            "expected SVG markup for known alias 'js'"
        );
        assert!(
            !icon.contains("stroke=\"currentColor\""),
            "should not be the fallback icon"
        );
    }

    #[test]
    fn test_unknown_language_returns_fallback() {
        let icon = lang_icon("not-a-real-language-xyz");
        assert_eq!(icon, FALLBACK_ICON);
    }
}
