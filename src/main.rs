// cargo run -- "C:\Users\phili\OneDrive\Documents\40tude.github.io\docs\06_programmation\rust\011_api_heroku\api_heroku.md"

// Display the number of words which will appear in the blog post
//
// Rust guideline compliant 2026-11-30

use regex::Regex;
use std::env;
use std::fmt::Write as _;
use std::fs;
use std::sync::LazyLock;

/// Number of words after which an excerpt is printed.
///
/// Matches the target article length of the blog (~3,000 words): beyond it, the
/// author is shown where the text could be split into a series.
const WORD_LIMIT: usize = 3000;

/// Number of words taken after `WORD_LIMIT` to build the excerpt.
const EXCERPT_WORDS: usize = 50;

/// Patterns removed (or rewritten) before counting, applied in this order.
///
/// Order matters: front matter, comments and code are removed before inline
/// code, images before links, and links before generic HTML tags. `<img>` and
/// `<iframe>` are removed whole, even when their attributes span several lines
/// (as in the blog's figure and video snippets): their `alt` and `title` are not
/// read on the page. The generic tag pattern stays on one line so that a lone `<`
/// in the text cannot swallow what follows.
const PATTERNS: [(&str, &str); 14] = [
    (r"(?s)\A---.*?\n---", ""),                  // YAML front matter
    (r"(?s)<!--.*?-->", ""),                     // HTML comments
    (r"(?ms)^[ \t]*```.*?^[ \t]*```[^\n]*", ""), // Code blocks (indented, "``` -->")
    (r"``[^\n]*?``|`[^`\n]+`", ""),              // Inline code (single or double)
    (r"!\[[^\]\n]*\]\([^)\n]*\)", ""),           // Images
    (r"\[([^\]\n]*)\]\([^)\n]*\)", "$1"),        // Links: keep the text
    (r"<(?:img|iframe)\b[^>]*>", ""),            // <img>, <iframe>, multi-line
    (r"<[^>\n]+>", ""),                          // HTML tags
    (r"(?m)\{\:.*?\}", ""),                      // Special markdown (IAL)
    (r"(?m)\[\^.*?\]:?", ""),                    // Footnotes
    (r"(?m)^>\s?", ""),                          // Blockquotes
    (r"(?m)^\|.*?\|$", ""),                      // Tables
    (r"(?m)^[-*_]{3,}$", ""),                    // Horizontal rules
    (r"(?s)\{\%.*?\%\}", ""),                    // Template tags
];

/// Compiled `PATTERNS`, built once on first use.
static CLEANERS: LazyLock<Vec<(Regex, &'static str)>> = LazyLock::new(|| {
    PATTERNS
        .iter()
        .map(|(pattern, replacement)| {
            let re = Regex::new(pattern).expect("hardcoded regex must compile");
            (re, *replacement)
        })
        .collect()
});

/// Returns the words a reader will actually read in a Jekyll markdown post.
fn words_to_read(text: &str) -> Vec<String> {
    // Normalize CRLF: with "\r\n", `$` in multi-line mode never matches before
    // "\r", so tables and horizontal rules would be counted.
    let mut cleaned = text.replace("\r\n", "\n");
    for (re, replacement) in CLEANERS.iter() {
        cleaned = re.replace_all(&cleaned, *replacement).into_owned();
    }
    cleaned.split_whitespace().map(str::to_owned).collect()
}

fn count_words_to_read(md_path: &str, word_limit: usize) -> String {
    let content = match fs::read_to_string(md_path) {
        Ok(c) => c,
        Err(e) => return format!("Error reading file: {e}"),
    };

    let words = words_to_read(&content);
    let word_count = words.len();

    let mut report = format!("Words to read : {word_count}");

    if word_count > word_limit {
        let paragraph_start = words[word_limit..]
            .iter()
            .take(EXCERPT_WORDS)
            .map(String::as_str)
            .collect::<Vec<&str>>()
            .join(" ");

        let sentence_end = paragraph_start
            .find(['.', '!', '?'])
            .map_or(paragraph_start.as_str(), |pos| &paragraph_start[..=pos]);

        write!(
            report,
            "\n\nExcerpt after {word_limit} words:\n{sentence_end}..."
        )
        .expect("writing to a String never fails");
    }

    report
}

fn main() {
    let args: Vec<String> = env::args().collect();
    if args.len() < 2 {
        eprintln!("Usage: {} <markdown_file.md>", args[0]);
        std::process::exit(1);
    }

    let result = count_words_to_read(&args[1], WORD_LIMIT);
    println!("{result}");
}

#[cfg(test)]
mod tests {
    use super::words_to_read;

    fn count(text: &str) -> usize {
        words_to_read(text).len()
    }

    #[test]
    fn double_backticks_inline_code() {
        assert_eq!(count("one ``a ` b`` two"), 2);
    }

    #[test]
    fn inline_code_does_not_span_lines() {
        // A lone backtick must not swallow the following paragraph.
        assert_eq!(count("one ` two\n\nthree four `x` five"), 6);
    }

    #[test]
    fn indented_code_block() {
        let text = "intro\n\n    ```rust\n    let x = 1;\n    ```\n\noutro";
        assert_eq!(words_to_read(text), ["intro", "outro"]);
    }

    #[test]
    fn fence_closed_inside_comment() {
        let text = "before\n<!--\n```rust\nlet x = 1;\n``` -->\nafter";
        assert_eq!(words_to_read(text), ["before", "after"]);
    }

    #[test]
    fn fence_closed_by_arrow_without_comment_opener() {
        let text = "before\n```rust\nlet x = 1;\n``` -->\nafter";
        assert_eq!(words_to_read(text), ["before", "after"]);
    }

    #[test]
    fn link_text_kept() {
        assert_eq!(
            words_to_read("see [the docs](https://example.com) now"),
            ["see", "the", "docs", "now"]
        );
    }

    #[test]
    fn internal_link_text_kept() {
        assert_eq!(
            words_to_read("read [episode 2]({%link docs/a/b.md%}) next"),
            ["read", "episode", "2", "next"]
        );
    }

    #[test]
    fn image_removed() {
        assert_eq!(words_to_read("a ![alt text](./img.webp) b"), ["a", "b"]);
    }

    #[test]
    fn lone_less_than_does_not_eat_next_line() {
        assert_eq!(count("if a < b then\nc > d ok"), 9);
    }

    #[test]
    fn html_tag_removed() {
        assert_eq!(
            words_to_read("<figure>\n<img src=\"x\" alt=\"y\"/>\n</figure> ok"),
            ["ok"]
        );
    }

    #[test]
    fn alt_of_multiline_img_not_counted() {
        let text = "a\n<img src=\"./assets/x.webp\"\n    alt=\"hidden alt words\"\n    style=\"max-width: 100%; height: auto;\"\n    loading=\"lazy\"\n/>\nb";
        assert_eq!(words_to_read(text), ["a", "b"]);
    }

    #[test]
    fn figcaption_text_counted() {
        let text = "<figure style=\"max-width: 900px; margin: auto;\">\n<img src=\"x.webp\"\n    alt=\"hidden\"\n/>\n<figcaption>Visible caption</figcaption>\n</figure>";
        assert_eq!(words_to_read(text), ["Visible", "caption"]);
    }

    #[test]
    fn multiline_figcaption_text_counted() {
        let text = "<figcaption style=\"text-align: center;\">\n    Why this video\n</figcaption>";
        assert_eq!(words_to_read(text), ["Why", "this", "video"]);
    }

    #[test]
    fn title_of_multiline_iframe_not_counted() {
        let text = "a\n<iframe\n    src=\"https://www.youtube.com/embed/ID\"\n    title=\"hidden video title\"\n    allowfullscreen>\n</iframe>\nb";
        assert_eq!(words_to_read(text), ["a", "b"]);
    }

    #[test]
    fn front_matter_removed() {
        let text = "---\ntitle: Hello world\nlang: en-US\n---\n\nBody text here";
        assert_eq!(words_to_read(text), ["Body", "text", "here"]);
    }

    #[test]
    fn crlf_table_and_rule_removed() {
        let text = "---\r\ntitle: x\r\n---\r\nintro\r\n| a | b |\r\n|---|---|\r\n\r\n---\r\noutro";
        assert_eq!(words_to_read(text), ["intro", "outro"]);
    }

    #[test]
    fn rule_in_body_not_front_matter() {
        // A horizontal rule later in the body must not be taken for front matter.
        assert_eq!(count("one two\n\n---\n\nthree"), 3);
    }
}
