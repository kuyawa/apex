# WebView — embedded web pages

**Status:** First slice implemented on macOS and Android.

`webview` is an AppView leaf control that reserves a rectangle for an
OS-rendered web surface. The application supplies an HTTPS URL through a text
state binding:

```apl
screen {
    fill "true"
    webview {
        bind "article_url"
        fill "true"
    }
}
```

The first slice supports `bind`, `fill`, `format`, and `when` only. It has no
JavaScript-to-AppScript bridge, no script evaluation, no navigation callbacks,
and no inline HTML source yet. An app asks for the separate **`webview`**
capability (In-app web pages) in its manifest; the user grants it for the run
in App Review.

## Host implementations

- **macOS:** `egui::EmbeddedView` reserves the rectangle; eframe reports its
  visible bounds, and the macOS `output_hook` positions a wry child WKWebView
  there. The web view is created on demand and removed when the scene or
  control leaves the view. Navigation is HTTPS-only; permission requests,
  popups, and downloads are denied; browsing is incognito.
- **Android:** Compose `AndroidView` hosts the system `WebView`, with
  HTTPS-only navigation, JavaScript enabled without a host bridge, file and
  content access disabled, and web storage/cookies/cache cleared on dispose.
  It occupies the remaining space of a `screen { fill "true" ... }`.

The control is an AppView surface, not an iframe or HTML document node. The
web engine owns the page content; APEX owns its rectangle, lifecycle, and
permission gate. The first slice permits one main-frame web view per app
window. `Open in browser` remains available to apps through `apex.browser.open_url`.

## Follow-ups

- Inline app-provided HTML (`with_html` / `loadDataWithBaseURL`) with a
  separate, explicit mode
- Load/navigation events and loading/error state exposed to AppScript
- Origin policy and an app-declared host allowlist
- Native accessibility-tree handoff, focus traversal, and keyboard shortcuts
- Linux/Windows wry adapters (child views are macOS, Windows, and X11 in wry;
  Wayland needs a GTK container)
