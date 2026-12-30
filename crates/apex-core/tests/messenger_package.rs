use std::path::Path;

use apex_core::apl::{LayoutKind, LayoutNode};
use apex_core::apx;
use apex_core::script::{Runtime, Value};

fn package_path() -> std::path::PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../..")
        .join("apps/v2/messenger/messenger.apx")
}

fn find_lan(node: &LayoutNode) -> Option<&LayoutNode> {
    if node.kind == LayoutKind::Lan {
        return Some(node);
    }
    node.children.iter().find_map(find_lan)
}

fn text(runtime: &Runtime, name: &str) -> String {
    match runtime.value(name) {
        Some(Value::Text(value)) => value.clone(),
        other => panic!("{name} is not text: {other:?}"),
    }
}

#[test]
fn messenger_is_a_local_network_home_room_with_a_lan_node() {
    let app = apx::load_path(&package_path()).expect("load Messenger");
    assert_eq!(app.manifest.id, "net.kuyawa.messenger");
    assert_eq!(app.manifest.permissions, ["local_network"]);
    let lan = find_lan(&app.layout).expect("Messenger LAN node");
    assert_eq!(lan.text.as_deref(), Some("Home"));
    assert_eq!(lan.bindings.as_deref(), Some("messages|peers"));
    assert_eq!(lan.checked.as_deref(), Some("mine"));
    assert_eq!(lan.action.as_deref(), Some("lan_changed"));
    fn find_chat(node: &LayoutNode) -> Option<&LayoutNode> {
        if node.kind == LayoutKind::Chat {
            return Some(node);
        }
        node.children.iter().find_map(find_chat)
    }
    assert!(matches!(app.runtime.value("mine"), Some(Value::List(_))));
    fn has_theme_icon(node: &LayoutNode) -> bool {
        node.kind == LayoutKind::Button
            && node.icon.as_deref() == Some("theme")
            && node.action.as_deref() == Some("apex.theme.cycle")
            || node.children.iter().any(has_theme_icon)
    }
    assert!(has_theme_icon(&app.layout), "Messenger theme icon button");
    assert!(
        app.layout
            .referenced_actions()
            .contains(&"apex.theme.toggle_contrast")
    );
    let chat = find_chat(&app.layout).expect("Messenger chat node");
    assert_eq!(chat.bind.as_deref(), Some("messages"));
    assert_eq!(chat.checked.as_deref(), Some("mine"));
    assert!(chat.empty.is_some());
    assert!(matches!(
        app.runtime.value("messages"),
        Some(Value::List(_))
    ));
    assert!(matches!(app.runtime.value("peers"), Some(Value::List(_))));
    assert!(matches!(app.runtime.value("mine"), Some(Value::List(_))));
}

#[test]
fn presence_action_reflects_the_room_list_and_send_fails_cleanly_without_lan() {
    let mut app = apx::load_path(&package_path()).expect("load Messenger");
    app.runtime
        .value_mut("peers")
        .map(|value| {
            *value = Value::List(vec![
                Value::Text("mini (you)".into()),
                Value::Text("Pixel".into()),
            ])
        })
        .unwrap();
    app.runtime.perform("lan_changed").unwrap();
    let presence = text(&app.runtime, "presence");
    assert!(presence.contains("2 online"), "{presence}");
    assert!(presence.contains("Pixel"), "{presence}");

    *app.runtime.value_mut("draft").unwrap() = Value::Text("hello Home".into());
    app.runtime.perform("send_message").unwrap();
    assert!(text(&app.runtime, "notice").contains("Could not send"));
}
