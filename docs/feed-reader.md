# Feed Reader — internet reader

- **Status:** Implemented and verified on macOS and Android.
- **App ID:** `net.kuyawa.feedreader` · **Version:** 0.2.0
- **Source:** `apps/v2/feed-reader/` · **Package:** `apps/v2/feed-reader/feed-reader.apx`
- **Permission:** `["internet", "webview"]` (Internet access and In-app web pages, both Moderate, default off)

Feed Reader is a small internet app with exactly three predefined sources:

- `https://news.ycombinator.com/rss` — Hacker News
- `https://feeds.arstechnica.com/arstechnica/index` — Ars Technica
- `https://theverge.com/rss/index.xml` — The Verge

![Feed Reader on macOS](images/feed-reader-mac.png)

![Feed Reader on Android](images/feed-reader-android.png)

Hacker News is selected and loaded automatically on open via the app's
`on_open` action. Choose a source button to select and load that feed, pick a
headline, and read the article in the in-app WebView. The reader is just a
minimal toolbar—**← Back** on the left and **Open in browser** on the right—and
the WebView filling the remaining window. No titles, labels, or footer are shown
while reading. **Open in browser** opens the original URL in the system browser.
The list shows only headlines; the date remains in the reader metadata. There is
no add-feed, import, edit, or search field.

The app uses the shared `internet` capability and AppScript's
`apex.fetch_feed(url)` builtin. The macOS and Android hosts both enforce the
permission, HTTPS-only fetch, timeout and size limits, and parse RSS/Atom into
aligned title/date/link/summary lists. A source that is unavailable produces a
visible status and an empty list, not a crash. Each source button selects and
fetches immediately; nothing is cached.

The `internet` and `webview` permissions are requested in App Review. Turning
Internet off leaves the app open, but the status reports that internet access
is off for the run. Turning In-app web pages off leaves a message in place of
the article view.

See [AppScript](AppScript.md) for the builtin contract and
[AppCapabilities](AppCapabilities.md) for the permission catalog.
