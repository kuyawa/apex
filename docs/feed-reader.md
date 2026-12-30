# Feed Reader — internet reader

- **Status:** Implemented and verified on macOS and Android.
- **App ID:** `net.kuyawa.feedreader` · **Version:** 0.2.0
- **Source:** `apps/v2/feed-reader/` · **Package:** `apps/v2/feed-reader/feed-reader.apx`
- **Permission:** `["internet"]` (Internet access, Moderate, default off)

Feed Reader is a small internet app with exactly three predefined sources:

- `https://news.ycombinator.com/rss` — Hacker News
- `https://www.engadget.com/rss.xml` — Engadget
- `https://theverge.com/rss/index.xml` — The Verge

![Feed Reader on macOS](images/feed-reader-mac.png)

![Feed Reader on Android](images/feed-reader-android.png)

Select a source, press **Refresh**, pick a headline, and read its feed summary.
**Open article** opens the original URL in the system browser. There is no
add-feed, import, edit, or search field.

The app uses the shared `internet` capability and AppScript's
`__fetch_feed(url)` builtin. The macOS and Android hosts both enforce the
permission, HTTPS-only fetch, timeout and size limits, and parse RSS/Atom into
aligned title/date/link/summary lists. A source that is unavailable (for
example Engadget's current HTTP 202 WAF challenge from this network) produces
a visible refresh status and an empty list, not a crash. Access to feed URLs
is refreshed on each press; nothing is cached.

The `internet` permission is requested in App Review. Turning it off leaves
the app open but Refresh reports that internet access is off for the run.

See [AppScript](AppScript.md) for the builtin contract and
[AppCapabilities](AppCapabilities.md) for the permission catalog.
