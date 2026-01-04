/// Parser module for extracting metadata from markdown files
pub mod markdown;

pub use markdown::{parse_markdown, Frontmatter, ParsedNote};
