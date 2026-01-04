/// Markdown parser for Obsidian notes
/// Handles frontmatter, tags, wikilinks, and content extraction
use regex::Regex;
use serde::{Deserialize, Serialize};

/// Parsed markdown note with extracted metadata
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ParsedNote {
    pub title: String,
    pub content: String,
    pub frontmatter: Option<Frontmatter>,
    pub tags: Vec<String>,
    pub wikilinks: Vec<String>,
    pub word_count: usize,
}

/// YAML frontmatter metadata
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Frontmatter {
    pub title: Option<String>,
    pub tags: Option<Vec<String>>,
    pub date: Option<String>,
    #[serde(flatten)]
    pub extra: serde_yaml::Value,
}

/// Parse markdown content and extract metadata
pub fn parse_markdown(content: &str) -> ParsedNote {
    let (frontmatter, body) = extract_frontmatter(content);
    let tags = extract_tags(&body);
    let wikilinks = extract_wikilinks(&body);
    let word_count = count_words(&body);

    // Get title from frontmatter or first heading
    let title = frontmatter
        .as_ref()
        .and_then(|fm| fm.title.clone())
        .unwrap_or_else(|| extract_first_heading(&body));

    ParsedNote {
        title,
        content: body,
        frontmatter,
        tags,
        wikilinks,
        word_count,
    }
}

/// Extract YAML frontmatter from markdown content
/// Returns (frontmatter, body)
fn extract_frontmatter(content: &str) -> (Option<Frontmatter>, String) {
    if !content.starts_with("---\n") && !content.starts_with("---\r\n") {
        return (None, content.to_string());
    }

    // Split by --- delimiter
    let parts: Vec<&str> = content.splitn(3, "---").collect();
    if parts.len() < 3 {
        return (None, content.to_string());
    }

    let yaml_str = parts[1].trim();
    let body = parts[2].trim_start_matches('\n').trim_start_matches("\r\n");

    // Parse YAML
    match serde_yaml::from_str::<Frontmatter>(yaml_str) {
        Ok(frontmatter) => (Some(frontmatter), body.to_string()),
        Err(_) => {
            // If YAML parsing fails, treat as regular content
            (None, content.to_string())
        }
    }
}

/// Extract hashtags from markdown content
/// Matches #word patterns
fn extract_tags(content: &str) -> Vec<String> {
    let re = Regex::new(r"#(\w+)").expect("Failed to compile tag regex");
    let mut tags: Vec<String> = re
        .captures_iter(content)
        .map(|cap| cap[1].to_string())
        .collect();

    // Remove duplicates while preserving order
    tags.sort();
    tags.dedup();
    tags
}

/// Extract wikilinks from markdown content
/// Matches [[link]] patterns
fn extract_wikilinks(content: &str) -> Vec<String> {
    let re = Regex::new(r"\[\[([^\]]+)\]\]").expect("Failed to compile wikilink regex");
    let mut wikilinks: Vec<String> = re
        .captures_iter(content)
        .map(|cap| cap[1].to_string())
        .collect();

    // Remove duplicates while preserving order
    wikilinks.sort();
    wikilinks.dedup();
    wikilinks
}

/// Count words in content
fn count_words(content: &str) -> usize {
    content.split_whitespace().count()
}

/// Extract first heading from markdown content
/// Looks for # heading format
fn extract_first_heading(content: &str) -> String {
    let re = Regex::new(r"^#+\s+(.+)$").expect("Failed to compile heading regex");

    for line in content.lines() {
        if let Some(cap) = re.captures(line) {
            return cap[1].to_string();
        }
    }

    // Fallback: use first line or default
    content
        .lines()
        .next()
        .unwrap_or("Untitled")
        .trim()
        .to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_markdown_with_frontmatter() {
        let content = r#"---
title: Test Note
tags:
  - rust
  - testing
date: 2026-01-05
---

# Test Note

This is a test note with #hashtag and [[wikilink]]."#;

        let parsed = parse_markdown(content);
        assert_eq!(parsed.title, "Test Note");
        assert!(parsed.frontmatter.is_some());
        assert!(parsed.tags.contains(&"hashtag".to_string()));
        assert!(parsed.wikilinks.contains(&"wikilink".to_string()));
    }

    #[test]
    fn test_extract_tags() {
        let content = "This is a #test with #multiple #tags and #test again";
        let tags = extract_tags(content);
        assert_eq!(tags, vec!["multiple", "tags", "test"]);
    }

    #[test]
    fn test_extract_wikilinks() {
        let content = "This has [[link1]] and [[link2]] and [[link1]] again";
        let links = extract_wikilinks(content);
        assert_eq!(links, vec!["link1", "link2"]);
    }

    #[test]
    fn test_count_words() {
        let content = "one two three four five";
        assert_eq!(count_words(content), 5);
    }
}
