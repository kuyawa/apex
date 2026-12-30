# Messenger — Local Home room

**App:** `Messenger` · **ID:** `net.kuyawa.messenger` · **Version:** 0.2.0
**Status:** Implemented and verified Mac↔Android on the same Wi-Fi.  
**Package:** `apps/v2/messenger/messenger.apx`

## Permissions

The manifest requests only **Local network** (`local_network`), a BASIC permission that is off by default. On Android it uses the normal sockets permission set plus Wi-Fi multicast state; the app also acquires a `MulticastLock`. macOS declares `NSLocalNetworkUsageDescription`. No account, URL, QR code, or internet connection is needed.

## First run: choose a name

On a fresh run Messenger shows a text field for a display name. Continue saves it
(1–32 characters; surrounding/repeated whitespace is cleaned) and switches to
the Home chat. Later runs load the saved name and skip this screen, and the name
is used for presence and message labels.

`__lan_profile_name()` reads the name; `__lan_profile_set(text)` returns whether
it was saved. macOS keeps `lan-profile.txt` under
`~/Library/Application Support/APEX`; Android uses the `apex.lan-profile`
shared preferences. There is no name editor yet and no account behind it.

## Chat UI

The chat is a two-scene APL app: a **name** scene gated by `showing_name`, then a
**chat** scene gated by `showing_chat`. The chat scene uses `screen { fill "true" }`:
its header is pinned at the top, the composer and notice are in the pinned
footer, and the message area consumes all remaining height and scrolls
independently (sticking to the newest message).

- `chat` binds the message text list and the parallel `mine` boolean list.
- Outgoing bubbles are violet and right-aligned; incoming bubbles are dark,
  left-aligned, and show the sender name above the text. The sender label uses
  the theme's `accent-text` token — purple in the violet theme — on both Mac and
  Android.
- The bottom row has a full-width `Message Home` text field followed by a
  compact square send button with a `➤` arrow glyph instead of a text label.
  Enter in the field also sends.
- The message list, peer list, draft, and toast live in memory only; the
  name alone persists. Closing or reloading clears the room. There is no
  offline queue or history.

### Inline appearance controls

Messenger opts out of the separate full-width Appearance bar. Its header
contains an `appearance { }` node beside the **Home** title: a theme icon
cycles System → Light → Dark → System (monitor / sun / moon artwork) and a
contrast icon toggles high contrast on/off. Hover text and accessibility labels
name the current state. These controls apply and persist the same per-app theme
preference and high-contrast setting as the host bar; changing theme does not
touch the LAN session. Both were verified to persist across app restarts.

The fresh-run screens and thread were checked on both hosts: Alex on the Mac and
Sam on Android. On subsequent opens/installs the name prompt was skipped and
the saved names appeared in presence and messages.

## Transport (no WebSocket server)

- IPv4 UDP multicast group `239.255.42.99`, port `42420`, scoped to the
  link-local subnet, with JSON messages carrying protocol `apex-messenger`.
- APL uses an invisible `lan` node:
  `lan "Home" { bindings "messages|peers" checked "mine" action "lan_changed" }`.
  The host writes the two text lists plus the boolean mine list and calls the
  action when they change.
- `__lan_send(text)` queues a message for the current Home room. Text is capped
  at 1,000 characters; empty/oversized text or no room returns false.
- Presence: `hello` every 2 seconds; a peer with no signal for 7 seconds
  expires. Leaving the app sends `bye`.
- Discovery is multicast. The host learns the source address of each `hello`;
  a receiver of a multicast hello sends a **unicast hello reply**, and messages
  go out by multicast plus unicast to every known peer. This fallback was
  needed on the test network because Android→Mac multicast did not arrive while
  phone→Mac unicast UDP did.
- Messages carry a message id so the multicast and unicast copies are shown
  only once. This is best-effort LAN delivery, not a guaranteed delivery
  receipt system.

## Verified on the real Wi-Fi LAN (v0.2.0)

1. App Review showed one BASIC Local network switch (off by default) on both
   Mac and Android.
2. On first run Mac showed the name field; entering **Alex** moved immediately
   to Home. Android showed the same field; **Sam** moved to Home. After a
   Mac restart and Android host reinstall, the prompt was skipped and the names
   remained **Alex** and **Sam** in presence and message labels.
3. Both showed **2 online — Alex (you) · Sam** / **Sam (you) · Alex**.
4. A Mac message, **Hello from Mac**, appeared right-aligned on Mac and
   left-aligned with the **Alex** label on Android.
5. Sam's reply, **Hello Alex from Sam**, appeared right-aligned on Android and
   left-aligned with the **Sam** label on Mac.

The room is participant-count agnostic: every peer keeps a map of all present
devices and sends each message to each known peer. The transport had previously
passed a simulated third-peer check (`Family-Test`, 3 online) using the same
protocol.

## Limitations / next security step

- **Not encrypted or authenticated.** This is a prototype plaintext local room;
  a device on the subnet that speaks the protocol could join or forge a name.
  Before using it on an untrusted network, add device identity keys and
  end-to-end encryption.
- Requires same subnet and a router that passes LAN traffic; guest Wi-Fi, AP
  isolation, or client isolation can block discovery/delivery.
- Names can collide; there is no name editor, one-to-one messaging, typing
  indicator, read receipt, attachments, history, or offline delivery.

## Screenshots

Android inline appearance header (System theme, contrast off), light theme,
and Dark with high contrast on:

![Android inline appearance header](images/android-messenger-inline-appearance.png)
![Android Light theme](images/android-messenger-light.png)
![Android Dark with high contrast](images/android-messenger-dark-contrast.png)

Mac inline appearance header, restored to System theme and contrast off:

![Mac inline appearance header](images/mac-messenger-appearance.webp)


![Mac incoming sender label in purple](images/mac-messenger-purple-sender.webp)
