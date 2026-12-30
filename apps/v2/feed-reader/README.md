# Feed Reader — three fixed feeds

Feed Reader is a small APEX internet app. It has exactly three built-in sources:

- [Hacker News](https://news.ycombinator.com/rss)
- [Ars Technica](https://feeds.arstechnica.com/arstechnica/index)
- [The Verge](https://theverge.com/rss/index.xml)

There is no add-feed, import, or search field. Hacker News is selected and
loaded when the app opens. Choose a source button to select and load that feed,
choose a headline, and read the article in the in-app WebView. The reader shows
only a Back / Open in browser toolbar and the article WebView filling the rest
of the window. **Open in browser** opens the original URL in the system browser.
The headline list shows only headlines; dates stay in the reader metadata.

The app requests **Internet access** and **In-app web pages** capabilities,
granted for the current run in App Review. Without Internet, opening the app
or choosing a source shows a message and does not fetch. Without In-app web
pages, the reader shows a message in place of the article. The shared fetch
enforces HTTPS, a 20-second timeout, a 2 MB response limit, and RSS/Atom
parsing; feed links must be HTTP(S).

## Files

- `feed-reader.apx` — packed package
- `source/manifest.json` — app identity, window, `internet` + `webview` permissions
- `source/layout.apl` — sources, headline list, article reader scenes
- `source/format.apf` — semantic theme formats
- `source/script.aps` — fixed feed URLs, on_open, source-selection/load, and read actions
- `source/icon.png` — RSS app icon

See [docs/feed-reader.md](../../docs/feed-reader.md) for the behavior and
verification record.
