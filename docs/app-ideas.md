# App ideas to test and show off APEX

**Status:** brainstorming, not a roadmap or spec  
**Written:** 2026-12-27  
**Current baseline:** Prototype 9 — macOS and Android AppBrowsers, kuyawa.net delivery, App Review, storage permission, ToDo 2 persistence

These are candidates for testing the ecosystem and demonstrating it. An app
earns its place if it proves a piece of the platform, not just if it looks
nice. Prefer small, complete apps that inspect a seam over large apps that
quietly reimplement half a runtime.

## What every showcase app should demonstrate

- One APX runs on macOS and Android from the same URL, without a platform
  fork in app code.
- It works in phone portrait/landscape and at desktop sizes without losing
  actions or text.
- It asks for the smallest capability it needs and behaves correctly when
  the user says no.
- It can be delivered from `https://kuyawa.net/apex/…`, opened temporarily,
  and installed locally with the same identity and data.
- Its failure states are honest: offline, malformed input, revoked grant,
  missing file, large data, no network.

The useful test is not only “does it launch?” It is can a second,
independent AppBrowser implementation interpret the same package? Does it
still work when the network is slow or a permission is denied? Does the
same app teach us where the runtime needs more API?

## Recommended order

| Order | App | What it tests | New runtime work | Size |
|---|---|---|---|---:|
| 1 | Control Sheet (“Kitchen Sink”) | Every current APL node and format, all script values/operators, error and empty states | None | S |
| 2 | Tic-Tac-Toe | Grid of stateful controls, conditional move validation, win/draw, reset, touch | None | S |
| 3 | Expense Ledger | Structured app data, money/date correctness, filters, editing, totals, CSV export | Richer storage API | M |
| 4 | Gallery | File picker, image display, zoom, metadata, memory and large assets | Files/media capability and image control | M |
| 5 | Feed Reader | Network scope, remote data, caching, offline and error handling | Network capability and text/JSON handling | M |
| 6 | Messenger | WebSocket text chat, reconnect/offline, message ordering, lifecycle | Network stream API and message-list UI | M |
| 7 | Clipboard Notes or Clipboard Board | Clipboard read/write permission, global actions, privacy UI | Clipboard capability | S |
| 8 | Selfie Booth | Camera permission, front preview, shutter, retake/save, denied path | Camera capability and image control | M |
| 9 | Camera QR Scanner | Camera permission, live capture, denied-camera path | Camera capability/API | M |
| 10 | Video Call | Camera + microphone together, live media, mute/camera-off, revocation, call UI | Camera, microphone, audio and realtime network/media APIs | L/XL |
| 11 | Depths (complex game) | Frame loop, input, sprites, audio, save state, lazy modules and asset packs | Graphics/audio/APM APIs | L/XL |
| 12 | Embedded Help / Docs Viewer | WebView as a sandboxed capability, origin scope, no app-capability leaks | WebView capability and isolation | M, high risk |

Control Sheet and Tic-Tac-Toe are intentionally first: they need no new host
capability and can be built with the APL/APF/APS surface that already exists.
They give us cross-platform visual/behavioral regression fixtures while we
design the harder capabilities.

## The candidates

### 1. Control Sheet — the regression app

**Status:** Implemented and verified on macOS and Android — see the
[Control Sheet implementation record](control-sheet.md). Open design questions
remain in that record.

A test harness, not a product. It shows every node the runtime supports
(labels, text fields, rows, stacks, table/list variants, buttons) and every
format value. A long text label, a list longer than the viewport, many rows,
short and long labels, an empty list, an invalid action path, a big number,
text input while the keyboard is open.

It tests APL coverage, APF coverage, state and action evaluation, focus,
scrolling, safe-area insets and responsive policies. Once another port exists,
its screenshots become a cheap conformance check.

Keep it mostly static; it should not request any permission. This is the
“does the runtime still render everything?” app.

### 2. Tic-Tac-Toe — the simple game

**Status:** Implemented and verified on macOS and Android — see the
[Tic-Tac-Toe implementation record](tic-tac-toe.md). Open design questions
remain in that record.

A 3×3 grid of button cells with two local players, turn indicator, win/draw
detection, reset, and disabled occupied cells. Optionally a tiny deterministic
computer opponent later.

It proves that small state, conditionals, strings/lists and repeated actions
are enough for a real game. It also tests touch/keyboard focus and a layout
that must stay square on a phone. It needs no timer, drawing surface, images,
network, audio, or permissions. A win should be legible to a screen reader,
not just colored.


**Tetris (canvas game):** the built follow-up — see [Tetris](tetris.md). The board, title, score, blocks, overlays and help are generic Canvas commands generated by APX script, adding the timer/frame-loop and low-level-input escape hatch that Tic-Tac-Toe intentionally did not need.

### 3. Expense Ledger — the real utility and storage probe

**SQLite follow-up:** [Expenses Database](expenses-database.md) is a separate SQLite-backed experiment with the first bundled AppScript module.

**Status:** Implemented as a verified list-first, two-scene in-memory prototype
on macOS and Android — see the [Expense Ledger implementation record](expense-ledger.md). Storage contract and export remain open questions.

Amount in cents (not floating point), category, date, note. Add/edit/delete,
monthly totals, category filter, sort, search, and optional CSV export.
Include a budget or “remaining this month” number.

This is the first app with a **real data schema** rather than a list of
strings. It forces us to answer questions before building:

- Do we add records/objects and dates to APS, or keep parallel lists?
- Does a storage API offer transactions, schema version and migration, or
  only a flat JSON file?
- If SQLite is used, is it a host-provided database service or an APM shipped
  with the app? SQLite is not a cross-platform source module by magic; the
  host needs a reviewed engine/library and the app still needs only its own
  data scope.
- What happens when Storage is denied? The app must still open; it should
  clearly say that changes are in memory only, or refuse the write — never
  pretend the data was saved.
- How does export work without granting the app arbitrary filesystem access?
  A user-picked destination via a Files capability is the likely answer.

Start with JSON or a tiny in-memory schema if that helps us evaluate the UI
before the storage contract exists; move to SQLite (or an equivalent runtime
storage API) only after the contract is clear. The important showcase is a
clean data model, not “we embedded a database”.

### 4. Gallery — pictures first, video later

**Status:** Implemented and verified on macOS, an Android API 35 emulator, and the physical phone — thumbnail Gallery with bundled sample images. EXIF and persistent library remain future. See [Gallery](gallery.md).

Start with: pick one image through the OS file picker, show it full-size,
zoom/pan, list EXIF basics, and keep a small recent-files list. Then add a
grid of user-selected images and thumbnails. Video is its own later project:
codecs, audio, seeking, platform media backends and memory behavior are a
much larger risk than showing a decoded image.

This app exposes whether APEX has a real media story: an image control,
content decoding, scaled textures, cache eviction, background decoding,
large-file memory limits, orientation, color profiles, and responsive
layout. The capability should be **user-picked file access**, not full photo
library access by default; a read-all-photos grant belongs in the higher
risk band.

Do not start by writing platform-specific photo-picker code inside the app.
The host broker should give the app a scoped handle to the selected file.

### 5. Feed Reader — the gentle network probe

Fetch a small public RSS/Atom feed over HTTPS, list titles, open an item to
read its text. Cache the last successful sync, show a clear offline state,
and handle slow responses, 404, invalid XML and a feed that is too large.

This tests a **network capability with host/purpose scope**, not just the
host's own app-package fetcher. It also needs enough text handling to parse a
response (or a small host fetch API that returns text/JSON). It is the
counterexample to “a URL is permission”: the app should not get unrestricted
network access to fetch the whole world just because it reads one feed.

A weather app or a reference-library client is an alternative; an RSS reader
needs no API key and is easier to test offline.

### 6. Messenger — realtime text over WebSockets

**Built as v0.1.0 — see [Messenger](messenger.md).**


A small one-room chat: a handful of participants or a local echo/bot, text
messages, timestamps, a connection indicator, and a send button. No account
system is needed for the first version. Use two devices or clients if
possible; an echo bot is enough to test the client loop.

This is the first persistent-connection app. It should use `wss://` only —
never an insecure `ws://` fallback — and its network capability should be
limited to the named chat host/path, not blanket internet access. Plain
WebSocket text is visible to the server; no end-to-end-encryption claim
unless a real design exists.

What it tests:

- connect → authenticated/encrypted channel → message exchange → close;
  explicit “connecting”, “connected”, “offline/retrying” states;
- reconnect with capped backoff, resumable history, message sequence numbers
  and duplicate suppression; what happens when the app is suspended or
  resumed;
- an offline outbox (pending, sent, failed) and ordering after reconnect;
- a scrolling message list with hundreds of rows, auto-scroll, long text,
  emoji, keyboard-open layout, and a clear error for an oversized message;
- treating remote text as untrusted display text — never render its HTML or
  execute links automatically;
- chat history in app storage only when Storage is granted. With Storage OFF,
  keep the session in memory and say so. Notifications are a separate
  optional capability for later, not an implicit permission.

### 7. Clipboard Notes — the tiny permission showcase

A tiny board with “save clipboard text” and “copy this note” buttons. It tests
Clipboard read/write as a capability, paste consent, clearing data, and
least-privilege wording. It can be useful and still fit in one screen.

The important negative case: copy/paste in the **address bar** is host-owned
and works without giving APEX apps clipboard access. An app-clipboard
permission is separate and should be classified before it exists. A
global-hotkey variant would test background/system integration later.

### 8. Selfie Booth — the camera-only photo app

**Built as v0.1.0 — see [Selfie Booth](selfie-booth.md).**

A friendly selfie camera: front-camera preview, shutter, countdown optional,
review, retake, and save to the app's own small gallery. A front/back switch
is useful; editing filters are not needed.

This should request only **Camera while in use**, plus **Storage** if it keeps
photos in app data. It must not request the microphone or the whole photo
library. “Save to Photos” would be a separate, user-mediated export and can
wait.

What it tests:

- camera permission prompt and the denied/revoked state; a device with no
  front camera; preview pauses and capture stops when the app backgrounds,
  locks, or the permission is revoked;
- a live preview surface with the right aspect ratio, orientation and
  preview mirroring while the saved image is not unintentionally mirrored;
- capture → freeze/review → retake/save; busy state while a capture is in
  flight; memory limits for full-resolution images and a large gallery grid;
- storage of photos only in the app's own scope; export later through a
  user-picked destination. The system camera indicator must remain visible;
  no background capture and no upload.

### 9. Camera QR Scanner — sensor permission and live data

**Built as v0.1.0 — see [QR Scanner](qr-scanner.md).**

Open the camera, scan a text/URL QR code, show the result and offer “open in
browser” (not “execute”). This exercises a camera capability, a preview
surface, frame processing, and the denied-permission state. It is a good
future showcase but not a prerequisite to storage, files, or the first game.

Keep the camera-only probes (Selfie Booth, Camera QR) separate from the
Video Call app that also needs the microphone. Never request unrelated
permissions for a demo.

### 10. Video Call — microphone, camera, and realtime media

A one-to-one call: local preview, remote video, mute microphone, camera off,
hang up, call timer, and a connection-quality indicator. The first test can
call a loopback/echo bot; two phones make it real. Group calls, screen
sharing, recording, filters, transcriptions, and background calls are out
of scope.

This is the fullest permission showcase: **Camera** and **Microphone** as
separate while-in-use grants, plus a network/media capability scoped to the
call service. Camera-off must leave audio working; microphone-off must leave
camera working; denying either must still let the user see what will run.
Revocation during a call must stop that track immediately and show it.

What it tests:

- simultaneous camera preview and microphone capture, audio routing and
  permission indicators; camera/mic stop on background or screen lock;
- realtime bidirectional media, not merely a WebSocket text channel.
  Signaling may use `wss://`; media may need WebRTC-style transport or a
  runtime media service, including echo cancellation, jitter/latency,
  adaptive quality, interruptions and reconnect;
- camera preview and remote-video rendering, rotate while in a call, audio
  focus/headphones, mute/camera toggle, permission revoked mid-call, and
  network loss;
- no automatic recording and no saved call data unless explicitly granted.
  Remote media and names are untrusted; call state and the runtime mic/camera
  indicators stay host-owned and visible.

Build this after Selfie Booth proves camera capture and Messenger proves a
persistent realtime connection. It will expose where a mature media stack is
needed instead of hand-built audio/video plumbing.

### 11. Depths — the complex game

A small complete top-down dungeon run: one screen per room, a few enemy
types, collectibles, a frame-based loop, sprites, sound, pause, and save
state. It is a stress test, not an engine project. After the first level, add
a downloadable level pack so the app graph actually has an **on-demand
module**: landing view, optional high-resolution art, extra levels, audio.

What it would exercise:

- 60 fps rendering budget, animation, input/pointer/keyboard, collision and
  timing, audio, asset decoding, texture cache and memory pressure.
- APM module loading and the asset graph; progressive download and
  cancellation; cache and resume; “play now, extra content later”.
- Save data with a version and migration; corruption recovery; a small
  resource budget.
- Pause/lifecycle/background behavior on macOS and Android.

Do not start it until a drawing/canvas API, a timer/frame loop, and a media
asset path are defined. A simple game (Tic-Tac-Toe, then Pong or Breakout)
should teach the event and tick model first. A giant world, 3D, or a custom
physics engine would be a separate project and obscure the platform lessons.

### 12. Embedded Help / Docs Viewer — the WebView question

The idea: an app with a page showing kuyawa documentation in an embedded web
view. It is useful for help content, and eventually for payment or login
pages, but it is the highest-risk idea on this list. A WebView can become a
back door around APEX layout, permissions and identity.

If we try it, make **webview its own capability** with an explicit origin
scope, separate cookies/storage, navigation rules, disabled native bridges
by default, and no inherited APEX capability grant. The page must not be
able to call files, camera, clipboard or storage just because the APEX app
is allowed. Host-owned browser chrome and the trust indicator should remain
visible.

This is a “can an app safely show a web document?” experiment, not the
default way to build an APEX app. Defer it until the capability and origin
isolation model exists.

## Permission showcase map

| App | Should request | Should never request |
|---|---|---|
| Gallery | Files: one user-picked file | Whole photo library by default |
| Feed Reader | Network: named feed origin | Unrestricted network, camera, microphone |
| Messenger | Network: named `wss://` host/path; optional Storage / Notifications | Camera, microphone, contacts |
| Clipboard Notes | Clipboard read/write | Files, network, camera, microphone |
| Selfie Booth | Camera while in use; optional Storage | Microphone, whole photo library |
| Camera QR Scanner | Camera while in use | Microphone, storage, contacts |
| Video Call | Camera + Microphone while in use; Network for call service | Contacts, photo library, automatic recording |

The exact capability names and risk bands are still a catalogue decision.
Under the provisional bands, camera and microphone while in use are
Yellow/Basic; always-on or background capture would rate higher. Request each
one independently — never turn a permission demo into an “allow everything”
app.

## Smaller probes worth keeping in mind

- **Tiny Metronome / Voice Note** — audio output/input, timing, background stop.
- **Camera Scanner** — see above.
- **Clipboard Board** — see above.
- **Kitchen-sink Color/Text** — font scaling, themes, light mode, RTL and
  accessibility; can live in Control Sheet.
- **Downloader / Export** — user-picked destination, progress, cancel, partial
  files, overwrite denial.
- **Notes with sync conflict** — two instances edit the same local data; what
  wins, what is shown. Do not build before the storage contract.
- **Clock / Reminder** — date/time and notifications; background wake policy.
- **System Info** — OS-wide system metrics (red risk) and a good reminder that
  some capabilities should be rare and obvious.

## Later distribution / update tests

After signing and update policies exist, use one existing app (Expense Ledger
or a game level pack) to test:

- installed copy preferred over URL fetch, offline launch, version display;
- update available/no update/stale peer-like cache scenarios;
- signature mismatch, wrong domain claim, unsigned side-loaded copy;
- uninstall/data deletion and reinstall with persistent storage;
- a deliberately missing module or resource while the rest of the app opens;
- a slow, paused and resumed download; cancellation and rollback.

These do not all need new apps. Reusing a stable app is better than inventing
another UI for each platform test.

## My suggested next three

1. **Control Sheet** — build it with today's runtime and keep it as a
   cross-platform test harness.
2. **Tic-Tac-Toe** — prove the current language and layout can deliver a
   complete, pleasant small game.
3. **Expense Ledger** — start with the simplest validated store and let it
   drive the design of structured app storage. SQLite is a candidate engine,
   not an architectural requirement.

Then the permissions sequence is natural: Gallery (user-picked files),
Feed Reader and Messenger (network scope and WebSocket), Clipboard Notes,
Selfie Booth (camera), Camera QR, and Video Call (camera + microphone +
realtime media), and finally Depths as the module/asset/performance stress
test. WebView stays near the end on purpose.
