/// Wraps each line of highlighted HTML with line number spans.
///
/// Transforms HTML like:
///   `<span class="kw">fn</span> main() {\n    ...\n}`
/// Into:
///   `<span class="line"><span class="ln"></span><span class="lc">...</span></span>`
///
/// Handles HTML tags spanning multiple lines by closing and reopening them at line boundaries.
pub(crate) fn wrap_lines_with_numbers(html: &str) -> String {
    let lines: Vec<&str> = html.split('\n').collect();
    let mut result = String::new();
    let mut open_tags: Vec<String> = Vec::new();

    for line in lines {
        result.push_str(r#"<span class="line"><span class="ln"></span><span class="lc">"#);

        // Reopen any tags that were open from the previous line
        for tag in &open_tags {
            result.push_str(tag);
        }

        // Process the line character by character to track tags
        let mut i = 0;
        let chars: Vec<char> = line.chars().collect();

        while i < chars.len() {
            if chars[i] == '<' {
                // Find the end of this tag
                let tag_start = i;
                while i < chars.len() && chars[i] != '>' {
                    i += 1;
                }
                if i < chars.len() {
                    i += 1; // Include the '>'
                }

                let tag: String = chars[tag_start..i].iter().collect();
                result.push_str(&tag);

                // Track opening and closing tags
                if tag.starts_with("</") {
                    // Closing tag - remove the most recent matching opening tag
                    if let Some(tag_name) = extract_tag_name(&tag) {
                        // Find and remove the matching opening tag from the stack
                        for j in (0..open_tags.len()).rev() {
                            if let Some(open_name) = extract_tag_name(&open_tags[j])
                                && open_name == tag_name
                            {
                                open_tags.remove(j);
                                break;
                            }
                        }
                    }
                } else if !tag.starts_with("<!") && !tag.ends_with("/>") {
                    // Opening tag (not a comment or self-closing)
                    open_tags.push(tag);
                }
            } else {
                result.push(chars[i]);
                i += 1;
            }
        }

        // Close any tags that are still open at the end of this line
        for tag in open_tags.iter().rev() {
            if let Some(tag_name) = extract_tag_name(tag) {
                result.push_str(&format!("</{}>", tag_name));
            }
        }

        result.push_str("</span></span>");
    }

    result
}

/// Extracts the tag name from an HTML tag string.
/// e.g., `<span class="foo">` -> "span", `</div>` -> "div"
fn extract_tag_name(tag: &str) -> Option<&str> {
    let tag = tag.trim_start_matches('<').trim_start_matches('/');
    let tag = tag.trim_end_matches('>').trim_end_matches('/');

    // Tag name ends at first whitespace or end of string
    tag.split_whitespace().next()
}

#[cfg(test)]
mod tests {
    use super::*;

    // Helper to wrap content in a single line span
    fn line(content: &str) -> String {
        format!(
            r#"<span class="line"><span class="ln"></span><span class="lc">{content}</span></span>"#
        )
    }

    // -- extract_tag_name tests --

    #[test]
    fn test_extract_tag_name_opening_with_attrs() {
        assert_eq!(extract_tag_name(r#"<span class="kw">"#), Some("span"));
    }

    #[test]
    fn test_extract_tag_name_closing() {
        assert_eq!(extract_tag_name("</span>"), Some("span"));
    }

    #[test]
    fn test_extract_tag_name_self_closing() {
        assert_eq!(extract_tag_name("<br/>"), Some("br"));
    }

    #[test]
    fn test_extract_tag_name_no_attrs() {
        assert_eq!(extract_tag_name("<div>"), Some("div"));
    }

    // -- wrap_lines_with_numbers tests --

    #[test]
    fn test_single_line_no_tags() {
        let result = wrap_lines_with_numbers("hello");
        assert_eq!(result, line("hello"));
    }

    #[test]
    fn test_multiple_lines_no_tags() {
        let result = wrap_lines_with_numbers("line1\nline2\nline3");
        let expected = format!("{}{}{}", line("line1"), line("line2"), line("line3"));
        assert_eq!(result, expected);
    }

    #[test]
    fn test_single_span_within_one_line() {
        let input = r#"<span class="kw">fn</span> main()"#;
        let result = wrap_lines_with_numbers(input);
        assert_eq!(result, line(input));
    }

    #[test]
    fn test_span_spanning_two_lines() {
        let input = "<span class=\"kw\">line1\nline2</span>";
        let result = wrap_lines_with_numbers(input);
        let expected = format!(
            "{}{}",
            line(r#"<span class="kw">line1</span>"#),
            line(r#"<span class="kw">line2</span>"#),
        );
        assert_eq!(result, expected);
    }

    #[test]
    fn test_nested_spans_spanning_lines() {
        let input = r#"<span class="a"><span class="b">x
y</span></span>"#;
        let result = wrap_lines_with_numbers(input);
        let expected = format!(
            "{}{}",
            line(r#"<span class="a"><span class="b">x</span></span>"#),
            line(r#"<span class="a"><span class="b">y</span></span>"#),
        );
        assert_eq!(result, expected);
    }

    #[test]
    fn test_empty_input() {
        let result = wrap_lines_with_numbers("");
        assert_eq!(result, line(""));
    }
}
