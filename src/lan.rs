use std::collections::{HashMap, HashSet};
use std::env;
use std::fs;
use std::net::{Ipv4Addr, SocketAddr, SocketAddrV4, UdpSocket};
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, MutexGuard, OnceLock};
use std::thread::JoinHandle;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use anyhow::{Context, Result, bail};
use serde_json::{Value as Json, json};

use crate::apl::{LayoutKind, LayoutNode};
use crate::script::{Runtime, Value};

/// Room-only multicast group for APEX Local Messenger. It is link-local and
/// never routed beyond the current Wi-Fi network.
const GROUP_ADDRESS: Ipv4Addr = Ipv4Addr::new(239, 255, 42, 99);
const PORT: u16 = 42420;
const PROTOCOL: &str = "apex-messenger";
const PROTOCOL_VERSION: u64 = 1;
const ANNOUNCE_EVERY: Duration = Duration::from_secs(2);
const PEER_TIMEOUT: Duration = Duration::from_secs(7);
const MAX_MESSAGE_CHARS: usize = 1000;

#[derive(Debug, Clone)]
pub struct Config {
    pub room: String,
    pub messages: String,
    pub peers: String,
    pub mine: String,
    pub action: String,
}

struct Peer {
    name: String,
    last_seen: Instant,
    addr: Option<SocketAddr>,
}

struct Shared {
    version: u64,
    peers: HashMap<String, Peer>,
    messages: Vec<String>,
    messages_mine: Vec<bool>,
    seen_messages: HashSet<String>,
    next_message: u64,
}

struct Session {
    config: Config,
    shared: Arc<Mutex<Shared>>,
    stop: Arc<AtomicBool>,
    socket: UdpSocket,
    thread: Option<JoinHandle<()>>,
    id: String,
    name: String,
    applied: Option<u64>,
}

static ACTIVE: OnceLock<Mutex<Option<Session>>> = OnceLock::new();

fn active() -> &'static Mutex<Option<Session>> {
    ACTIVE.get_or_init(|| Mutex::new(None))
}

fn lock<T>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
    mutex.lock().unwrap_or_else(|error| error.into_inner())
}

/// Extract the `lan "Home" { bindings "messages|peers" action "lan_changed" }`
/// configuration from a loaded layout.
pub fn config_from_layout(node: &LayoutNode) -> Option<Config> {
    if node.kind == LayoutKind::Lan {
        let room = node.text.as_deref()?.trim();
        if room.is_empty() {
            return None;
        }
        let bindings: Vec<&str> = node
            .bindings
            .as_deref()?
            .split('|')
            .map(str::trim)
            .filter(|name| !name.is_empty())
            .collect();
        if bindings.len() != 2 {
            return None;
        }
        return Some(Config {
            room: room.to_owned(),
            messages: bindings[0].to_owned(),
            peers: bindings[1].to_owned(),
            mine: node.checked.clone()?,
            action: node.action.clone()?,
        });
    }
    node.children.iter().find_map(config_from_layout)
}

pub fn start(config: Config) -> Result<()> {
    stop();
    let socket = bind_socket()?;
    let speaker = socket
        .try_clone()
        .context("cloning the LAN multicast socket")?;
    let id = instance_id();
    let saved_name = profile_name();
    let name = if saved_name.is_empty() {
        device_name()
    } else {
        saved_name
    };
    let mut peers = HashMap::new();
    peers.insert(
        id.clone(),
        Peer {
            name: name.clone(),
            last_seen: Instant::now(),
            addr: None,
        },
    );
    let shared = Arc::new(Mutex::new(Shared {
        version: 0,
        peers,
        messages: Vec::new(),
        messages_mine: Vec::new(),
        seen_messages: HashSet::new(),
        next_message: 0,
    }));
    let stop = Arc::new(AtomicBool::new(false));
    let thread_shared = Arc::clone(&shared);
    let thread_stop = Arc::clone(&stop);
    let room = config.room.clone();
    let thread_id = id.clone();
    let thread_name = name.clone();
    let thread = std::thread::Builder::new()
        .name("apex-lan".to_owned())
        .spawn(move || {
            receive_loop(
                socket,
                thread_shared,
                thread_stop,
                room,
                thread_id,
                thread_name,
            )
        })
        .context("starting the LAN receive thread")?;
    *lock(active()) = Some(Session {
        config,
        shared,
        stop,
        socket: speaker,
        thread: Some(thread),
        id,
        name,
        applied: None,
    });
    Ok(())
}

pub fn stop() {
    let Some(active) = ACTIVE.get() else {
        return;
    };
    let taken = lock(active).take();
    if let Some(mut session) = taken {
        session.stop.store(true, Ordering::Relaxed);
        if let Some(thread) = session.thread.take() {
            let _ = thread.join();
        }
    }
}

/// Apply pending peer/message snapshots to the current app runtime. Returns
/// true when the script `lan_changed` action was invoked.
pub fn sync(runtime: &mut Runtime) -> Result<bool> {
    let Some(active) = ACTIVE.get() else {
        return Ok(false);
    };
    let (config, messages, peers, mine) = {
        let mut guard = lock(active);
        let Some(session) = guard.as_mut() else {
            return Ok(false);
        };
        let self_id = session.id.clone();
        let view = {
            let mut shared = lock(&session.shared);
            prune_locked(&mut shared, &self_id);
            if session.applied == Some(shared.version) {
                return Ok(false);
            }
            session.applied = Some(shared.version);
            let other_names: Vec<String> = shared
                .peers
                .iter()
                .filter(|(id, _)| *id != &self_id)
                .map(|(_, peer)| peer.name.clone())
                .collect();
            let mut names = Vec::new();
            if let Some(me) = shared.peers.get(&self_id) {
                names.push(format!("{} (you)", me.name));
            }
            let mut other_names = other_names;
            other_names.sort();
            names.extend(other_names);
            (shared.messages.clone(), names, shared.messages_mine.clone())
        };
        (session.config.clone(), view.0, view.1, view.2)
    };
    let list = |items: Vec<String>| Value::List(items.into_iter().map(Value::Text).collect());
    match runtime.value_mut(&config.messages) {
        Some(slot) => *slot = list(messages),
        None => bail!("LAN messages state `{}` is missing", config.messages),
    }
    match runtime.value_mut(&config.peers) {
        Some(slot) => *slot = list(peers),
        None => bail!("LAN peers state `{}` is missing", config.peers),
    }
    match runtime.value_mut(&config.mine) {
        Some(slot) => {
            *slot = Value::List(mine.into_iter().map(Value::Bool).collect());
        }
        None => bail!("LAN mine-state `{}` is missing", config.mine),
    }
    runtime.perform(&config.action)?;
    Ok(true)
}

/// Send a message to everyone in the current Home room. Returns false for an
/// empty/oversized message, no active LAN session, or a socket failure.
pub fn send_message(text: &str) -> bool {
    if text.trim().is_empty() || text.chars().count() > MAX_MESSAGE_CHARS {
        return false;
    }
    let Some(active) = ACTIVE.get() else {
        return false;
    };
    let mut guard = lock(active);
    let Some(session) = guard.as_mut() else {
        return false;
    };
    let (mid, addresses) = {
        let mut shared = lock(&session.shared);
        shared.next_message += 1;
        let addresses: Vec<SocketAddr> = shared
            .peers
            .iter()
            .filter(|(id, _)| *id != &session.id)
            .filter_map(|(_, peer)| peer.addr)
            .collect();
        (format!("{}:{}", session.id, shared.next_message), addresses)
    };
    let packet = json!({
        "proto": PROTOCOL,
        "v": PROTOCOL_VERSION,
        "kind": "message",
        "room": session.config.room,
        "id": session.id,
        "name": session.name,
        "mid": mid,
        "text": text,
    })
    .to_string()
    .into_bytes();
    let mut accepted = session
        .socket
        .send_to(&packet, SocketAddrV4::new(GROUP_ADDRESS, PORT))
        .is_ok();
    for address in addresses {
        accepted |= session.socket.send_to(&packet, address).is_ok();
    }
    if !accepted {
        return false;
    }
    let mut shared = lock(&session.shared);
    shared.seen_messages.insert(mid);
    shared.messages.push(format!("{}: {}", session.name, text));
    shared.messages_mine.push(true);
    shared.version = shared.version.wrapping_add(1);
    true
}

fn bind_socket() -> Result<UdpSocket> {
    let socket = socket2::Socket::new(
        socket2::Domain::IPV4,
        socket2::Type::DGRAM,
        Some(socket2::Protocol::UDP),
    )?;
    socket.set_reuse_address(true)?;
    socket.bind(&SocketAddrV4::new(Ipv4Addr::UNSPECIFIED, PORT).into())?;
    let socket: UdpSocket = socket.into();
    socket.set_read_timeout(Some(Duration::from_millis(250)))?;
    socket.set_multicast_loop_v4(true)?;
    socket.join_multicast_v4(&GROUP_ADDRESS, &Ipv4Addr::UNSPECIFIED)?;
    Ok(socket)
}

fn receive_loop(
    socket: UdpSocket,
    shared: Arc<Mutex<Shared>>,
    stop: Arc<AtomicBool>,
    room: String,
    id: String,
    name: String,
) {
    let mut buffer = [0_u8; 8192];
    let mut next_announce = Instant::now();
    while !stop.load(Ordering::Relaxed) {
        let now = Instant::now();
        if now >= next_announce {
            let hello = json!({
                "proto": PROTOCOL,
                "v": PROTOCOL_VERSION,
                "kind": "hello",
                "room": room,
                "id": id,
                "name": name,
            })
            .to_string();
            let _ = socket.send_to(hello.as_bytes(), SocketAddrV4::new(GROUP_ADDRESS, PORT));
            next_announce = now + ANNOUNCE_EVERY;
        }
        if let Ok((length, from)) = socket.recv_from(&mut buffer) {
            handle_datagram(&socket, &shared, &room, &id, &name, &buffer[..length], from);
        }
        prune_shared(&shared, &id);
    }
    let bye = json!({
        "proto": PROTOCOL,
        "v": PROTOCOL_VERSION,
        "kind": "bye",
        "room": room,
        "id": id,
        "name": name,
    })
    .to_string();
    let _ = socket.send_to(bye.as_bytes(), SocketAddrV4::new(GROUP_ADDRESS, PORT));
}

fn handle_datagram(
    socket: &UdpSocket,
    shared: &Arc<Mutex<Shared>>,
    room: &str,
    self_id: &str,
    self_name: &str,
    bytes: &[u8],
    from: SocketAddr,
) {
    let Ok(packet) = serde_json::from_slice::<Json>(bytes) else {
        return;
    };
    if packet.get("proto").and_then(Json::as_str) != Some(PROTOCOL)
        || packet.get("v").and_then(Json::as_u64) != Some(PROTOCOL_VERSION)
        || packet.get("room").and_then(Json::as_str) != Some(room)
    {
        return;
    }
    let Some(sender_id) = packet.get("id").and_then(Json::as_str) else {
        return;
    };
    if sender_id == self_id {
        return;
    }
    let name = packet
        .get("name")
        .and_then(Json::as_str)
        .unwrap_or("Device")
        .trim();
    let name = if name.is_empty() { "Device" } else { name };
    let mut shared = lock(shared);
    let now = Instant::now();
    let changed = match packet.get("kind").and_then(Json::as_str) {
        Some("hello") => {
            let changed = upsert_peer(&mut shared, sender_id, name, Some(from), now);
            if changed {
                shared.version = shared.version.wrapping_add(1);
            }
            changed
        }
        Some("bye") => {
            let removed = shared.peers.remove(sender_id).is_some();
            if removed {
                shared.version = shared.version.wrapping_add(1);
            }
            removed
        }
        Some("message") => {
            let Some(text) = packet.get("text").and_then(Json::as_str) else {
                return;
            };
            let Some(mid) = packet.get("mid").and_then(Json::as_str) else {
                return;
            };
            if text.is_empty() || text.chars().count() > MAX_MESSAGE_CHARS {
                return;
            }
            if !shared.seen_messages.insert(mid.to_owned()) {
                return;
            }
            upsert_peer(&mut shared, sender_id, name, Some(from), now);
            let clean_name = shared
                .peers
                .get(sender_id)
                .map(|peer| peer.name.clone())
                .unwrap_or_else(|| name.to_owned());
            shared.messages.push(format!("{clean_name}: {text}"));
            shared.messages_mine.push(false);
            shared.version = shared.version.wrapping_add(1);
            true
        }
        _ => false,
    };
    let _ = changed;
    let hello = packet.get("kind").and_then(Json::as_str) == Some("hello");
    let direct = packet
        .get("direct")
        .and_then(Json::as_bool)
        .unwrap_or(false);
    if hello && !direct {
        let reply = json!({
            "proto": PROTOCOL,
            "v": PROTOCOL_VERSION,
            "kind": "hello",
            "direct": true,
            "room": room,
            "id": self_id,
            "name": self_name,
        })
        .to_string();
        let _ = socket.send_to(reply.as_bytes(), from);
    }
}

fn upsert_peer(
    shared: &mut Shared,
    id: &str,
    name: &str,
    addr: Option<SocketAddr>,
    now: Instant,
) -> bool {
    let clean = if name.is_empty() { "Device" } else { name };
    let changed = shared
        .peers
        .get(id)
        .is_none_or(|peer| peer.name != clean || peer.addr != addr);
    shared.peers.insert(
        id.to_owned(),
        Peer {
            name: clean.to_owned(),
            last_seen: now,
            addr,
        },
    );
    changed
}

fn prune_shared(shared: &Arc<Mutex<Shared>>, self_id: &str) {
    let mut guard = lock(shared);
    prune_locked(&mut guard, self_id);
}

fn prune_locked(shared: &mut Shared, self_id: &str) {
    let now = Instant::now();
    let before = shared.peers.len();
    shared.peers.retain(|id, peer| {
        id == self_id || now.saturating_duration_since(peer.last_seen) <= PEER_TIMEOUT
    });
    if shared.peers.len() != before {
        shared.version = shared.version.wrapping_add(1);
    }
}

fn instance_id() -> String {
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|duration| duration.as_nanos())
        .unwrap_or_default();
    format!("{nanos:x}-{:x}", std::process::id())
}

fn profile_path() -> Option<PathBuf> {
    if let Some(path) = env::var_os("APEX_LAN_PROFILE") {
        return Some(PathBuf::from(path));
    }
    let root = if cfg!(target_os = "macos") {
        env::var_os("HOME").map(|home| PathBuf::from(home).join("Library/Application Support/APEX"))
    } else if cfg!(target_os = "windows") {
        env::var_os("APPDATA").map(|app_data| PathBuf::from(app_data).join("APEX"))
    } else {
        env::var_os("XDG_DATA_HOME")
            .map(PathBuf::from)
            .or_else(|| env::var_os("HOME").map(|home| PathBuf::from(home).join(".local/share")))
            .map(|base| base.join("APEX"))
    }?;
    Some(root.join("lan-profile.txt"))
}

fn clean_profile_name(raw: &str) -> Option<String> {
    let clean = raw.split_whitespace().collect::<Vec<_>>().join(" ");
    if clean.is_empty() || clean.chars().count() > 32 {
        None
    } else {
        Some(clean)
    }
}

pub fn profile_name() -> String {
    let Some(path) = profile_path() else {
        return String::new();
    };
    fs::read_to_string(path)
        .ok()
        .and_then(|value| clean_profile_name(&value))
        .unwrap_or_default()
}

pub fn save_profile_name(raw: &str) -> bool {
    let Some(name) = clean_profile_name(raw) else {
        return false;
    };
    let Some(path) = profile_path() else {
        return false;
    };
    if let Some(parent) = path.parent()
        && fs::create_dir_all(parent).is_err()
    {
        return false;
    }
    fs::write(&path, format!("{name}\n")).is_ok()
}

fn device_name() -> String {
    if let Ok(name) = std::env::var("APEX_DEVICE_NAME") {
        let name = name.trim();
        if !name.is_empty() {
            return name.to_owned();
        }
    }
    if let Ok(name) = std::env::var("HOSTNAME") {
        let name = name.trim().trim_end_matches(".local");
        if !name.is_empty() {
            return name.to_owned();
        }
    }
    if let Ok(output) = std::process::Command::new("hostname").arg("-s").output() {
        let name = String::from_utf8_lossy(&output.stdout).trim().to_owned();
        if !name.is_empty() {
            return name;
        }
    }
    "Mac".to_owned()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn shared() -> Arc<Mutex<Shared>> {
        Arc::new(Mutex::new(Shared {
            version: 0,
            peers: HashMap::from([(
                "me".to_owned(),
                Peer {
                    name: "Me".to_owned(),
                    last_seen: Instant::now(),
                    addr: None,
                },
            )]),
            messages: Vec::new(),
            messages_mine: Vec::new(),
            seen_messages: HashSet::new(),
            next_message: 0,
        }))
    }

    fn socket_placeholder() -> UdpSocket {
        UdpSocket::bind("127.0.0.1:0").unwrap()
    }

    #[test]
    fn profile_names_are_trimmed_and_bounded() {
        assert_eq!(
            clean_profile_name("  Ana   Maria  "),
            Some("Ana Maria".into())
        );
        assert_eq!(clean_profile_name("   "), None);
        assert_eq!(clean_profile_name(&"x".repeat(33)), None);
    }

    #[test]
    fn config_reads_room_bindings_and_action() {
        let layout = crate::apl::parse(
            r##"scene { lan "Home" { bindings "messages|peers" checked "mine" action "lan_changed" } }"##,
        )
        .unwrap();
        let config = config_from_layout(&layout).unwrap();
        assert_eq!(config.room, "Home");
        assert_eq!(config.messages, "messages");
        assert_eq!(config.peers, "peers");
        assert_eq!(config.mine, "mine");
        assert_eq!(config.action, "lan_changed");
    }

    #[test]
    fn hello_message_duplicate_and_bye_are_room_scoped() {
        let shared = shared();
        let hello =
            json!({"proto":PROTOCOL,"v":1,"kind":"hello","room":"Home","id":"a","name":"Ana"})
                .to_string();
        let from: SocketAddr = "192.0.2.1:42420".parse().unwrap();
        handle_datagram(
            &socket_placeholder(),
            &shared,
            "Home",
            "me",
            "Me",
            hello.as_bytes(),
            from,
        );
        handle_datagram(
            &socket_placeholder(),
            &shared,
            "Other",
            "me",
            "Me",
            hello.as_bytes(),
            from,
        );
        assert_eq!(lock(&shared).peers.len(), 2);

        let message = json!({"proto":PROTOCOL,"v":1,"kind":"message","room":"Home","id":"a","name":"Ana","mid":"a:1","text":"hello Home"}).to_string();
        handle_datagram(
            &socket_placeholder(),
            &shared,
            "Home",
            "me",
            "Me",
            message.as_bytes(),
            from,
        );
        handle_datagram(
            &socket_placeholder(),
            &shared,
            "Home",
            "me",
            "Me",
            message.as_bytes(),
            from,
        );
        let guard = lock(&shared);
        assert_eq!(guard.messages, ["Ana: hello Home"]);
        assert_eq!(guard.messages_mine, [false]);
        drop(guard);

        let bye = json!({"proto":PROTOCOL,"v":1,"kind":"bye","room":"Home","id":"a","name":"Ana"})
            .to_string();
        handle_datagram(
            &socket_placeholder(),
            &shared,
            "Home",
            "me",
            "Me",
            bye.as_bytes(),
            from,
        );
        assert_eq!(lock(&shared).peers.len(), 1);
    }
}
