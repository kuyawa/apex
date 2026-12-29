# Messenger — Local Home room

**App:** `Messenger` · **ID:** `net.kuyawa.messenger` · **Version:** 0.1.0  
**Status:** Implemented and verified Mac↔Android on the same Wi-Fi.  
**Package:** `apps/v2/messenger/messenger.apx`

## Permissions

The manifest requests only **Local network** (`local_network`), a BASIC permission that is off by default. On Android it uses the normal sockets permission set plus Wi-Fi multicast state; the app also acquires a `MulticastLock`. macOS declares `NSLocalNetworkUsageDescription`. No account, URL, QR code, or internet connection is needed.

## Behavior

Every running Messenger on the same LAN is a peer of the fixed group **Home**.
Opening the app automatically joins it and shows the other devices currently
present. There is no owner, sign-in, invite code, or host device. Messages are
sent to the whole group; a device that joins after a message misses it.

- Presence: each participant sends `hello` every 2 seconds; a peer with no
  signal for 7 seconds expires. Leaving the app sends `bye`.
- Names are automatic: the Mac hostname (shown as `Macmini`) and the Android
  device model (shown as `M2101K7BL`). The local participant is marked `(you)`.
- The message list, peer list, and draft live in memory only. Closing or
  reloading Messenger clears the room; there is no offline queue or history.

## Transport (no WebSocket server)

- IPv4 UDP multicast group `239.255.42.99`, port `42420`, scoped to the
  link-local subnet, with JSON messages carrying protocol `apex-messenger`.
- APL uses an invisible `lan` node:
  `lan "Home" { bindings "messages|peers" action "lan_changed" }`.
  The host writes the two text lists and calls the action when they change.
- `__lan_send(text)` queues a message for the current Home room. Text is capped
  at 1,000 characters; empty/oversized text or no room returns false.
- Discovery is multicast. The host learns the source address of each `hello`;
  a receiver of a multicast hello sends a **unicast hello reply**, and messages
  go out by multicast plus unicast to every known peer. This fallback was
  needed on the test network because Android→Mac multicast did not arrive while
  phone→Mac unicast UDP did.
- Messages carry a message id so the multicast and unicast copies are shown
  only once. This is best-effort LAN delivery, not a guaranteed delivery
  receipt system.

## Verified on the real Wi-Fi LAN

1. Mac App Review: one BASIC Local network switch, off by default. Android
   showed the same capability (and no other permission such as storage or
   camera).
2. After enabling, Android showed **2 online — M2101K7BL (you) · Macmini**;
   the Mac showed **2 online — Macmini (you) · M2101K7BL**.
3. A Mac message appeared on Android.
4. An Android reply appeared on Mac. (The first Android send hit
   `NetworkOnMainThreadException`; sends now run on a dedicated sender thread.)

The room code is participant-count agnostic: every peer keeps a map of all
present devices and sends each message to each known peer. The end-to-end test
used two devices (one Mac, one Android); a simulated third peer (`Family-Test`)
made both show “3 online” and its message. See the Android screenshots.

## Limitations / next security step

- **Not encrypted or authenticated.** This is a prototype plaintext local room;
  a device on the subnet that speaks the protocol could join or forge a name.
  Before using it on an untrusted network, add device identity keys and
  end-to-end encryption.
- Requires same subnet and a router that passes LAN traffic; guest Wi-Fi, AP
  isolation, or client isolation can block discovery/delivery.
- Automatic names can collide; there is no editable profile name yet, and no
  one-to-one messaging, typing indicator, read receipts, attachments, history,
  or offline delivery.


## Screenshots (Android)

![Messenger App Review with Local network permission](images/android-messenger-review.png)
![Home with both Mac and Android peers online](images/android-messenger-home.png)
![Mac message received on Android](images/android-messenger-message-from-mac.png)
![Android reply received by the Mac](images/android-messenger-message-from-android.png)
![Three peers online during the simulated third-device check](images/android-messenger-three-peers.png)
