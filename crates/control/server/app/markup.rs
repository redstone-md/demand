//! Descriptions and changelogs written by people outside this instance, made safe to show: Markdown or HTML
//! in, a small set of HTML out. Scripts, styles, frames, forms and event handlers are dropped.

use std::collections::{HashMap, HashSet};
use std::sync::LazyLock;

use ammonia::Builder;
use pulldown_cmark::{Options, Parser, html};
use url::Url;

/// Pictures load from these hosts only, so a description cannot tell its author who read it.
const IMAGE_HOSTS: &[&str] = &[
    "cdn.modrinth.com",
    "cdn-raw.modrinth.com",
    "media.forgecdn.net",
    "cdn.feed-the-beast.com",
    "cdn.technicpack.net",
    "wsrv.nl",
    "i.imgur.com",
    "img.shields.io",
    "raw.githubusercontent.com",
    "user-images.githubusercontent.com",
    "github.com",
];
/// Longer texts are cut before they are parsed.
const MAX_BYTES: usize = 256 * 1024;

static CLEANER: LazyLock<Builder<'static>> = LazyLock::new(|| {
    let mut builder = Builder::default();
    builder
        // `h1` belongs to the page.
        .rm_tags(["h1", "map", "area", "article", "aside", "footer", "header", "nav"])
        .add_tag_attributes("img", ["loading", "referrerpolicy"])
        .set_tag_attribute_value("img", "loading", "lazy")
        .set_tag_attribute_value("img", "referrerpolicy", "no-referrer")
        .set_tag_attribute_value("a", "target", "_blank")
        .link_rel(Some("noopener noreferrer nofollow"))
        .url_schemes(HashSet::from(["https", "http", "mailto"]))
        .url_relative(ammonia::UrlRelative::Deny)
        .tag_attributes(HashMap::from([
            ("a", HashSet::from(["href", "title"])),
            ("img", HashSet::from(["src", "alt", "title", "width", "height"])),
            ("td", HashSet::from(["colspan", "rowspan"])),
            ("th", HashSet::from(["colspan", "rowspan"])),
            ("ol", HashSet::from(["start"])),
        ]))
        .attribute_filter(|element, attribute, value| match (element, attribute) {
            ("img", "src") => {
                let host = Url::parse(value).ok().filter(|url| url.scheme() == "https");
                host.is_some_and(|url| url.host_str().is_some_and(|host| IMAGE_HOSTS.contains(&host)))
                    .then(|| value.into())
            }
            _ => Some(value.into()),
        });
    builder
});

/// HTML by a stranger as HTML the page can hold.
pub fn clean_html(text: &str) -> String {
    CLEANER.clean(cut(text)).to_string()
}

/// Markdown, which may contain HTML, as HTML the page can hold.
pub fn clean_markdown(text: &str) -> String {
    let options = Options::ENABLE_TABLES | Options::ENABLE_STRIKETHROUGH | Options::ENABLE_TASKLISTS;
    let mut rendered = String::new();
    html::push_html(&mut rendered, Parser::new_ext(cut(text), options));
    CLEANER.clean(&rendered).to_string()
}

fn cut(text: &str) -> &str {
    let mut end = text.len().min(MAX_BYTES);
    while !text.is_char_boundary(end) {
        end -= 1;
    }
    &text[..end]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn markup_keeps_text_and_drops_what_runs_or_tracks() {
        let source = "## Hi\n\n**bold** <script>alert(1)</script><img src=x onerror=alert(1)>\n\
            <a href=\"javascript:alert(1)\">x</a> <iframe src=\"https://evil.example\"></iframe>\n\n\
            ![pixel](https://evil.example/p.png) ![shot](https://cdn.modrinth.com/a.webp)";
        let html = clean_markdown(source);
        assert!(html.contains("<h2>Hi</h2>") && html.contains("<strong>bold</strong>"));
        for unsafe_part in ["script", "onerror", "javascript:", "iframe", "evil.example"] {
            assert!(!html.contains(unsafe_part), "{unsafe_part} in {html}");
        }
        assert!(html.contains("https://cdn.modrinth.com/a.webp") && html.contains("no-referrer"));
    }
}
