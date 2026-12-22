//! Secrets kept out of debug text.
//!
//! The rules of the plugin development kit's `redact_secrets`, which this
//! crate cannot depend on, and one more: a provider's error text may name a
//! key without a whole URL around it.

use crate::is_sensitive_query_key;

/// What a redacted secret is replaced with.
const REDACTED: &str = "<redacted>";

/// Path segments after which every further segment of a URL is a secret: the
/// webhook id and token of Discord (`/api/webhooks/<id>/<token>`), Slack
/// (`/services/T…/B…/<secret>`), Mattermost and Rocket.Chat
/// (`/hooks/<id>[/<token>]`), Home Assistant (`/api/webhook/<id>`) and an
/// Apprise configuration key (`/notify/<key>`).
const SECRET_PATH_MARKERS: &[&str] = &["webhooks", "webhook", "hooks", "services", "notify"];

/// The shortest path segment the shape heuristic treats as an opaque token.
const MIN_TOKEN_SEGMENT: usize = 20;

/// Replace the secrets a URL can carry with [`REDACTED`], everywhere a URL,
/// a relative URL or a bare key parameter appears in `text`.
///
/// Meant for debug text — a transport error, an upstream body — that may quote
/// the request URL of a channel whose URL *is* the credential. Inside every
/// `scheme://…` it redacts:
///
/// * userinfo (`https://user:pass@host` → `https://<redacted>@host`);
/// * every query value (`?token=…`, `?key=…`, `?apikey=…`, and any other) and
///   the fragment;
/// * every path segment after a known hook path (`webhooks`, `webhook`,
///   `hooks`, `services`, `notify`);
/// * a Telegram bot token segment (`/bot<id>:<secret>/…`);
/// * any other path segment that looks like an opaque token: at least
///   20 characters of `[A-Za-z0-9-_.~:=+%]` mixing letters and digits.
///
/// Outside a `scheme://…` it redacts every query value of a relative URL
/// (`/api?t=search&r=…`) and the value of a key parameter on its own
/// (`apikey=…`, `passkey=…`). Other text is returned unchanged.
pub(crate) fn redact_secrets(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut rest = text;
    while let Some(separator) = rest.find("://") {
        // Past the whole delimiter: it may be multibyte punctuation such as `：`.
        let scheme_start = rest[..separator]
            .char_indices()
            .rfind(|&(_, c)| !(c.is_ascii_alphanumeric() || matches!(c, '+' | '-' | '.')))
            .map_or(0, |(index, c)| index + c.len_utf8());
        if scheme_start == separator {
            // `://` with no scheme in front of it is not a URL.
            push_outside_url(&mut out, &rest[..separator + 3]);
            rest = &rest[separator + 3..];
            continue;
        }
        let end = rest[separator + 3..]
            .find(ends_url)
            .map_or(rest.len(), |index| separator + 3 + index);
        push_outside_url(&mut out, &rest[..scheme_start]);
        out.push_str(&redact_url(&rest[scheme_start..end]));
        rest = &rest[end..];
    }
    push_outside_url(&mut out, rest);
    out
}

/// Whether `c` ends a URL quoted in running text.
fn ends_url(c: char) -> bool {
    c.is_whitespace() || matches!(c, '"' | '\'' | '`' | '<' | '>' | ')' | ']' | '}')
}

/// Append text that holds no `scheme://…`, one run between URL delimiters at
/// a time.
fn push_outside_url(out: &mut String, text: &str) {
    for run in text.split_inclusive(ends_url) {
        let word = run.trim_end_matches(ends_url);
        let (head, query) = match word.split_once('?') {
            Some((head, query)) => (head, Some(query)),
            None => (word, None),
        };
        for pair in head.split_inclusive(['&', ';', ',']) {
            push_bare_pair(out, pair);
        }
        if let Some(query) = query {
            out.push('?');
            push_query(out, query);
        }
        out.push_str(&run[word.len()..]);
    }
}

/// Append `key=value` with its value replaced when the key names a
/// credential. `pair` may end with its separator, and other characters may
/// stand before the key.
fn push_bare_pair(out: &mut String, pair: &str) {
    let value_end = pair.trim_end_matches(['&', ';', ',']).len();
    if let Some((before, value)) = pair[..value_end].split_once('=')
        && !value.is_empty()
    {
        let key = before
            .rsplit(|c: char| !(c.is_ascii_alphanumeric() || matches!(c, '_' | '-')))
            .next()
            .unwrap_or(before);
        if is_sensitive_query_key(key) {
            out.push_str(before);
            out.push('=');
            out.push_str(REDACTED);
            out.push_str(&pair[value_end..]);
            return;
        }
    }
    out.push_str(pair);
}

/// Append a URL query with every value replaced.
fn push_query(out: &mut String, query: &str) {
    for (index, pair) in query.split('&').enumerate() {
        if index > 0 {
            out.push('&');
        }
        match pair.split_once('=') {
            Some((key, value)) if !value.is_empty() => {
                out.push_str(key);
                out.push('=');
                out.push_str(REDACTED);
            }
            Some((key, _)) => {
                out.push_str(key);
                out.push('=');
            }
            None if looks_like_token(pair) => out.push_str(REDACTED),
            None => out.push_str(pair),
        }
    }
}

fn redact_url(url: &str) -> String {
    let Some(separator) = url.find("://") else {
        return url.to_string();
    };
    let (scheme, rest) = (&url[..separator + 3], &url[separator + 3..]);
    let (before_fragment, fragment) = match rest.split_once('#') {
        Some((before, fragment)) => (before, Some(fragment)),
        None => (rest, None),
    };
    let (before_query, query) = match before_fragment.split_once('?') {
        Some((before, query)) => (before, Some(query)),
        None => (before_fragment, None),
    };
    let (authority, path) = match before_query.find('/') {
        Some(index) => before_query.split_at(index),
        None => (before_query, ""),
    };

    let mut out = String::with_capacity(url.len());
    out.push_str(scheme);
    push_authority(&mut out, authority);

    let mut after_marker = false;
    for (index, segment) in path.split('/').enumerate() {
        if index > 0 {
            out.push('/');
        }
        if segment.is_empty() {
            continue;
        }
        if after_marker || looks_like_token(segment) {
            out.push_str(REDACTED);
        } else if segment.starts_with("bot") && segment.contains(':') {
            out.push_str("bot");
            out.push_str(REDACTED);
        } else {
            out.push_str(segment);
        }
        if SECRET_PATH_MARKERS
            .iter()
            .any(|marker| segment.eq_ignore_ascii_case(marker))
        {
            after_marker = true;
        }
    }

    if let Some(query) = query {
        out.push('?');
        push_query(&mut out, query);
    }
    if let Some(fragment) = fragment {
        out.push('#');
        if !fragment.is_empty() {
            out.push_str(REDACTED);
        }
    }
    out
}

/// Append a URL authority (`user:pass@host:port`) with its userinfo, if it
/// has one, replaced by [`REDACTED`]. Every redaction of a URL in this crate
/// strips userinfo through here.
pub(crate) fn push_authority(out: &mut String, authority: &str) {
    match authority.rsplit_once('@') {
        Some((_, host)) => {
            out.push_str(REDACTED);
            out.push('@');
            out.push_str(host);
        }
        None => out.push_str(authority),
    }
}

fn looks_like_token(segment: &str) -> bool {
    segment.len() >= MIN_TOKEN_SEGMENT
        && segment.chars().all(|c| {
            c.is_ascii_alphanumeric() || matches!(c, '-' | '_' | '.' | '~' | ':' | '=' | '+' | '%')
        })
        && segment.chars().any(|c| c.is_ascii_digit())
        && segment.chars().any(|c| c.is_ascii_alphabetic())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn redacts_url_userinfo() {
        assert_eq!(
            redact_secrets("GET https://operator:hunter2@example.invalid/api failed"),
            "GET https://<redacted>@example.invalid/api failed"
        );
    }

    #[test]
    fn a_url_after_multibyte_punctuation_is_still_redacted() {
        assert_eq!(
            redact_secrets("Request failed：https://example.invalid/?token=secret"),
            "Request failed：https://example.invalid/?token=<redacted>"
        );
    }

    #[test]
    fn redacts_every_query_value_and_the_fragment() {
        assert_eq!(
            redact_secrets(
                "https://example.invalid/message?token=abc&key=def&apikey=ghi&empty=&flag#frag"
            ),
            "https://example.invalid/message?token=<redacted>&key=<redacted>&apikey=<redacted>&empty=&flag#<redacted>"
        );
    }

    #[test]
    fn redacts_a_discord_webhook_id_and_token() {
        assert_eq!(
            redact_secrets(
                "error sending request for url (https://discord.invalid/api/webhooks/123/abc)"
            ),
            "error sending request for url (https://discord.invalid/api/webhooks/<redacted>/<redacted>)"
        );
    }

    #[test]
    fn redacts_a_slack_services_path() {
        assert_eq!(
            redact_secrets("https://hooks.slack.invalid/services/T000/B000/XXXX"),
            "https://hooks.slack.invalid/services/<redacted>/<redacted>/<redacted>"
        );
    }

    #[test]
    fn redacts_hooks_webhook_and_notify_paths() {
        assert_eq!(
            redact_secrets("https://chat.invalid/hooks/abc/def"),
            "https://chat.invalid/hooks/<redacted>/<redacted>"
        );
        assert_eq!(
            redact_secrets("http://ha.invalid:8123/api/webhook/abc"),
            "http://ha.invalid:8123/api/webhook/<redacted>"
        );
        assert_eq!(
            redact_secrets("http://apprise.invalid/notify/key1"),
            "http://apprise.invalid/notify/<redacted>"
        );
    }

    #[test]
    fn redacts_a_telegram_bot_token_segment() {
        assert_eq!(
            redact_secrets("https://api.telegram.invalid/bot12:ab/sendMessage"),
            "https://api.telegram.invalid/bot<redacted>/sendMessage"
        );
    }

    #[test]
    fn redacts_an_opaque_token_shaped_segment() {
        assert_eq!(
            redact_secrets("https://push.invalid/a1b2c3d4e5f6a7b8c9d0/notifications/Example"),
            "https://push.invalid/<redacted>/notifications/Example"
        );
        // Short, word-like or digit-only segments are left alone.
        assert_eq!(
            redact_secrets("http://signal.invalid:8080/v2/send"),
            "http://signal.invalid:8080/v2/send"
        );
    }

    #[test]
    fn redacts_a_key_named_outside_a_url() {
        for (text, expected) in [
            (
                "Invalid key apikey=MARKER-SECRET",
                "Invalid key apikey=<redacted>",
            ),
            (
                "(passkey=MARKER-SECRET) refused",
                "(passkey=<redacted>) refused",
            ),
            (
                "bad request: /api?t=search&r=MARKER-SECRET&q=example",
                "bad request: /api?t=<redacted>&r=<redacted>&q=<redacted>",
            ),
            (
                "t=search&APIKEY=MARKER-SECRET&q=example",
                "t=search&APIKEY=<redacted>&q=example",
            ),
            (
                "api_key=MARKER-SECRET; token=MARKER-SECRET, done",
                "api_key=<redacted>; token=<redacted>, done",
            ),
            (
                "GET api?r=MARKER-SECRET via https://u:MARKER-SECRET@x.invalid/a?r=MARKER-SECRET then r=MARKER-SECRET",
                "GET api?r=<redacted> via https://<redacted>@x.invalid/a?r=<redacted> then r=<redacted>",
            ),
        ] {
            assert_eq!(redact_secrets(text), expected);
        }
        for text in [
            "Why? Because limit=5 and q=example",
            "Request limit reached (50/50); try again, later",
            "apikey= is empty",
            "  spaced \t text \u{ff1a} kept \n",
            "",
        ] {
            assert_eq!(redact_secrets(text), text);
        }
    }

    #[test]
    fn leaves_text_without_urls_alone_and_handles_several_urls() {
        assert_eq!(
            redact_secrets("HTTP 500: upstream exploded"),
            "HTTP 500: upstream exploded"
        );
        assert_eq!(redact_secrets("odd :// marker"), "odd :// marker");
        assert_eq!(
            redact_secrets("a https://x.invalid/?k=1 b \"https://u:p@y.invalid\" c"),
            "a https://x.invalid/?k=<redacted> b \"https://<redacted>@y.invalid\" c"
        );
    }
}
