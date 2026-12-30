use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;

use anyhow::{Context, Result, bail};
use quick_xml::Reader;
use quick_xml::events::{BytesStart, Event};

use crate::script::Value;

const FETCH_TIMEOUT: Duration = Duration::from_secs(20);
const MAX_FEED_BYTES: u64 = 2_000_000;
const MAX_SUMMARY_CHARS: usize = 900;
const MAX_ARTICLES: usize = 50;

static INTERNET_GRANTED: AtomicBool = AtomicBool::new(false);

/// Whether the current app has the Internet access capability for this run.
pub fn set_granted(granted: bool) {
    INTERNET_GRANTED.store(granted, Ordering::Relaxed);
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct FeedArticle {
    pub title: String,
    pub date: String,
    pub summary: String,
    pub link: String,
}

/// Fetches and parses an RSS 2.0 or Atom feed.
///
/// This is the implementation behind AppScript's `apex.fetch_feed` host function.
/// Its return shape is `[status, titles, dates, links, summaries]`.
pub fn fetch_for_script(url: &str) -> Value {
    match fetch(url) {
        Ok(items) => {
            let status = match items.len() {
                0 => "The feed returned no articles.".to_owned(),
                1 => "Loaded 1 article. Select it to read.".to_owned(),
                count => format!("Loaded {count} articles. Select a headline to read."),
            };
            feed_value(&status, &items)
        }
        Err(error) => feed_value(&format!("Could not refresh: {error:#}"), &[]),
    }
}

fn feed_value(status: &str, items: &[FeedArticle]) -> Value {
    let column = |values: Vec<String>| Value::List(values.into_iter().map(Value::Text).collect());
    Value::List(vec![
        Value::Text(status.to_owned()),
        column(items.iter().map(|item| item.title.clone()).collect()),
        column(items.iter().map(|item| item.date.clone()).collect()),
        column(items.iter().map(|item| item.link.clone()).collect()),
        column(items.iter().map(|item| item.summary.clone()).collect()),
    ])
}

fn fetch(url: &str) -> Result<Vec<FeedArticle>> {
    if !INTERNET_GRANTED.load(Ordering::Relaxed) {
        bail!(
            "Internet access is off for this run. Reopen Feed Reader and turn on Internet access in App Review."
        );
    }
    let parsed = url::Url::parse(url).with_context(|| format!("invalid feed URL `{url}`"))?;
    if parsed.scheme() != "https" {
        bail!("only HTTPS feed URLs are allowed");
    }
    let agent: ureq::Agent = ureq::Agent::config_builder()
        .timeout_global(Some(FETCH_TIMEOUT))
        .https_only(true)
        .max_redirects(5)
        .build()
        .into();
    let mut response = agent
        .get(parsed.as_str())
        .header(
            "Accept",
            "application/rss+xml, application/atom+xml, application/xml, text/xml;q=0.9, */*;q=0.1",
        )
        .header("User-Agent", "APEX FeedReader/0.2")
        .call()
        .with_context(|| format!("requesting {url}"))?;
    let status = response.status().as_u16();
    if status != 200 {
        bail!("the server returned HTTP {status}");
    }
    let bytes = response
        .body_mut()
        .with_config()
        .limit(MAX_FEED_BYTES)
        .read_to_vec()
        .with_context(|| format!("downloading {url}"))?;
    let text = std::str::from_utf8(&bytes).context("the feed was not valid UTF-8")?;
    parse_feed(text, parsed.as_str())
}

pub fn parse_feed(text: &str, base_url: &str) -> Result<Vec<FeedArticle>> {
    let mut reader = Reader::from_str(text);
    reader.config_mut().trim_text(false);
    let mut articles = Vec::new();
    let mut current: Option<FeedArticle> = None;
    let mut capture: Option<(usize, String)> = None;
    let mut captured = String::new();
    let mut depth = 0usize;
    let mut root = None;
    loop {
        match reader.read_event().context("reading the feed XML")? {
            Event::Start(element) => {
                depth += 1;
                let tag = local_name(element.name());
                if depth == 1 {
                    root = Some(tag.clone());
                }
                if matches!(tag.as_str(), "item" | "entry") {
                    current = Some(FeedArticle::default());
                    capture = None;
                    captured.clear();
                    continue;
                }
                let Some(article) = current.as_mut() else {
                    continue;
                };
                if tag == "link" {
                    let (has_href, href) = link_href(&element)?;
                    if has_href {
                        if article.link.is_empty()
                            && let Some(href) = href
                        {
                            article.link = href;
                        }
                    } else if capture.is_none() {
                        capture = Some((depth, tag));
                        captured.clear();
                    }
                } else if capture.is_none() && is_capture_field(&tag) {
                    capture = Some((depth, tag));
                    captured.clear();
                }
            }
            Event::Empty(element) => {
                let tag = local_name(element.name());
                if let Some(article) = current.as_mut()
                    && tag == "link"
                {
                    let (has_href, href) = link_href(&element)?;
                    if has_href && article.link.is_empty() {
                        article.link = href.unwrap_or_default();
                    }
                }
            }
            Event::Text(text) => {
                if capture.is_some() {
                    let decoded = text.decode().context("decoding feed text")?;
                    let value = quick_xml::escape::unescape(&decoded)
                        .map(|value| value.into_owned())
                        .unwrap_or_else(|_| decoded.into_owned());
                    captured.push_str(&value);
                }
            }
            Event::CData(text) => {
                if capture.is_some() {
                    captured.push_str(&text.decode().context("decoding feed CDATA")?);
                }
            }
            Event::GeneralRef(reference) => {
                if capture.is_some() {
                    if let Some(character) = reference
                        .resolve_char_ref()
                        .context("decoding a numeric feed entity")?
                    {
                        captured.push(character);
                    } else {
                        let name = reference.decode().context("decoding a feed entity")?;
                        if let Some(value) = quick_xml::escape::resolve_xml_entity(&name) {
                            captured.push_str(value);
                        }
                    }
                }
            }
            Event::End(element) => {
                let tag_matches = local_name(element.name());
                if let Some((capture_depth, tag)) = &capture
                    && *capture_depth == depth
                {
                    if let Some(article) = current.as_mut() {
                        apply_field(article, tag, &captured);
                    }
                    capture = None;
                    captured.clear();
                }
                if matches!(tag_matches.as_str(), "item" | "entry")
                    && let Some(mut article) = current.take()
                {
                    article.title = collapse_whitespace(&article.title);
                    article.link = resolve_link(base_url, article.link.trim());
                    article.date = normalize_date(&article.date);
                    article.summary = clean_summary(&article.summary);
                    if !article.title.is_empty()
                        && !article.link.is_empty()
                        && is_web_link(&article.link)
                    {
                        articles.push(article);
                        if articles.len() >= MAX_ARTICLES {
                            break;
                        }
                    }
                }
                depth = depth.saturating_sub(1);
            }
            Event::Eof => break,
            _ => {}
        }
    }
    if !matches!(root.as_deref(), Some("rss" | "feed" | "rdf")) {
        bail!("this URL did not return an RSS or Atom feed");
    }
    Ok(articles)
}

fn local_name(name: quick_xml::name::QName<'_>) -> String {
    String::from_utf8_lossy(name.as_ref()).to_ascii_lowercase()
}

fn is_capture_field(tag: &str) -> bool {
    matches!(
        tag,
        "title"
            | "link"
            | "pubdate"
            | "published"
            | "updated"
            | "description"
            | "summary"
            | "content"
    )
}

/// Returns `(has_href_attribute, alternate_href)`.
fn link_href(element: &BytesStart<'_>) -> Result<(bool, Option<String>)> {
    let mut href = None;
    let mut rel = None;
    let mut has_href = false;
    for attribute in element.attributes() {
        let attribute = attribute.context("reading a feed link attribute")?;
        let value = attribute
            .normalized_value(quick_xml::XmlVersion::Implicit1_0)
            .context("decoding a feed link attribute")?
            .into_owned();
        match attribute.key.local_name().as_ref() {
            b"href" => {
                has_href = true;
                href = Some(value);
            }
            b"rel" => rel = Some(value),
            _ => {}
        }
    }
    let alternate = href.filter(|_| {
        matches!(rel.as_deref(), None | Some("") | Some("alternate"))
            || rel
                .as_deref()
                .is_some_and(|rel| rel.eq_ignore_ascii_case("alternate"))
    });
    Ok((has_href, alternate))
}

fn apply_field(article: &mut FeedArticle, tag: &str, value: &str) {
    match tag {
        "title" if article.title.is_empty() => {
            article.title = value.trim().to_owned();
        }
        "link" if article.link.is_empty() => {
            article.link = value.trim().to_owned();
        }
        "pubdate" | "published" if article.date.is_empty() => {
            article.date = value.trim().to_owned();
        }
        "updated" if article.date.is_empty() => {
            article.date = value.trim().to_owned();
        }
        "description" | "summary" | "content" if article.summary.is_empty() => {
            article.summary = value.trim().to_owned();
        }
        _ => {}
    }
}

fn resolve_link(base_url: &str, link: &str) -> String {
    if link.is_empty() {
        return String::new();
    }
    url::Url::parse(base_url)
        .and_then(|base| base.join(link))
        .map(|url| url.to_string())
        .unwrap_or_else(|_| link.to_owned())
}

fn is_web_link(link: &str) -> bool {
    url::Url::parse(link).is_ok_and(|url| matches!(url.scheme(), "http" | "https"))
}

fn normalize_date(value: &str) -> String {
    let value = value.trim();
    if value.is_ascii()
        && value.len() >= 10
        && value.as_bytes()[4] == b'-'
        && value.as_bytes()[7] == b'-'
        && value[..4]
            .chars()
            .all(|character| character.is_ascii_digit())
    {
        return value[..10].to_owned();
    }
    let tokens: Vec<&str> = value.split_whitespace().collect();
    for index in 1..tokens.len().saturating_sub(1) {
        let month = match tokens[index]
            .trim_end_matches(',')
            .to_ascii_lowercase()
            .as_str()
        {
            "jan" => "01",
            "feb" => "02",
            "mar" => "03",
            "apr" => "04",
            "may" => "05",
            "jun" => "06",
            "jul" => "07",
            "aug" => "08",
            "sep" => "09",
            "oct" => "10",
            "nov" => "11",
            "dec" => "12",
            _ => continue,
        };
        let day = tokens[index - 1].trim_end_matches(',');
        let year = tokens[index + 1].trim_end_matches(',');
        if day.chars().all(|character| character.is_ascii_digit())
            && year.len() == 4
            && year.chars().all(|character| character.is_ascii_digit())
        {
            return format!("{year}-{month}-{:0>2}", day.pad_left(2));
        }
    }
    value.to_owned()
}

trait PadLeft {
    fn pad_left(&self, width: usize) -> String;
}

impl PadLeft for str {
    fn pad_left(&self, width: usize) -> String {
        format!("{self:0>width$}")
    }
}

fn clean_summary(value: &str) -> String {
    let mut plain = String::with_capacity(value.len());
    let mut in_tag = false;
    for character in value.chars() {
        match character {
            '<' => {
                in_tag = true;
                plain.push(' ');
            }
            '>' => in_tag = false,
            _ if !in_tag => plain.push(character),
            _ => {}
        }
    }
    let plain = plain
        .replace("&amp;", "&")
        .replace("&quot;", "\"")
        .replace("&lt;", "<")
        .replace("&gt;", ">")
        .replace("&nbsp;", " ")
        .replace("&hellip;", "…")
        .replace("&mdash;", "—")
        .replace("&ndash;", "–")
        .replace("&#39;", "'")
        .replace("&#x27;", "'");
    let plain = decode_numeric_entities(&plain);
    let collapsed = collapse_whitespace(&plain);
    if collapsed.eq_ignore_ascii_case("comments") {
        return String::new();
    }
    if collapsed.chars().count() > MAX_SUMMARY_CHARS {
        let mut result: String = collapsed.chars().take(MAX_SUMMARY_CHARS).collect();
        result.push('…');
        result
    } else {
        collapsed
    }
}

fn decode_numeric_entities(value: &str) -> String {
    let mut output = String::with_capacity(value.len());
    let mut rest = value;
    while let Some(start) = rest.find("&#") {
        output.push_str(&rest[..start]);
        let tail = &rest[start..];
        if let Some(end) = tail.find(';') {
            let body = &tail[2..end];
            let number = body
                .strip_prefix('x')
                .or_else(|| body.strip_prefix('X'))
                .and_then(|hex| u32::from_str_radix(hex, 16).ok())
                .or_else(|| body.parse::<u32>().ok());
            if let Some(character) = number.and_then(char::from_u32) {
                output.push(character);
                rest = &tail[end + 1..];
                continue;
            }
        }
        output.push_str("&#");
        rest = &tail[2..];
    }
    output.push_str(rest);
    output
}

fn collapse_whitespace(value: &str) -> String {
    value.split_whitespace().collect::<Vec<_>>().join(" ")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_rss_titles_dates_and_cdata_summary() {
        let xml = r#"<rss><channel><title>Feed</title><item><title>First &amp; Best</title><link>https://example.com/a</link><pubDate>Wed, 30 Dec 2026 16:50:14 +0000</pubDate><description><![CDATA[<p>Hello <b>world</b> &amp; welcome.</p>]]></description></item></channel></rss>"#;
        let items = parse_feed(xml, "https://example.com/feed").unwrap();
        assert_eq!(items.len(), 1);
        assert_eq!(items[0].title, "First & Best");
        assert_eq!(items[0].date, "2026-12-30");
        assert_eq!(items[0].summary, "Hello world & welcome.");
        let numeric = parse_feed(
            r#"<rss><channel><item><title>N</title><link>https://example.com/n</link><description>More&#8230; &#x2713;</description></item></channel></rss>"#,
            "https://example.com/feed",
        )
        .unwrap();
        assert_eq!(numeric[0].summary, "More… ✓");
        assert_eq!(items[0].link, "https://example.com/a");
    }

    #[test]
    fn parses_atom_href_links_and_iso_dates() {
        let xml = r#"<feed xmlns="http://www.w3.org/2005/Atom"><title>Feed</title><entry><title>Atom story</title><link rel="alternate" href="https://example.com/atom"/><published>2026-12-30T12:04:09-05:00</published><summary>Plain summary.</summary></entry></feed>"#;
        let items = parse_feed(xml, "https://example.com/feed").unwrap();
        assert_eq!(items.len(), 1);
        assert_eq!(items[0].title, "Atom story");
        assert_eq!(items[0].date, "2026-12-30");
        assert_eq!(items[0].summary, "Plain summary.");
        assert_eq!(items[0].link, "https://example.com/atom");
    }

    #[test]
    fn rejects_non_feed_markup() {
        let error = parse_feed("<html><body>nope</body></html>", "https://example.com/")
            .unwrap_err()
            .to_string();
        assert!(error.contains("RSS or Atom"), "{error}");
    }
}
