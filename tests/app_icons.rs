use std::path::Path;

use apex_appbrowser::apx;

#[test]
fn all_four_apps_have_net_kuyawa_ids_and_icons() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    for (app, expected_id) in [
        ("hello", "net.kuyawa.hello"),
        ("counter", "net.kuyawa.counter"),
        ("todo", "net.kuyawa.todo"),
        ("todo2", "net.kuyawa.todo2"),
    ] {
        let loaded = apx::load_path(&root.join(format!("apps/v2/{app}/{app}.apx"))).unwrap();
        assert_eq!(loaded.manifest.id, expected_id);
        let icon = loaded.icon.as_ref().expect("manifest icon should load");
        assert_eq!((icon.width(), icon.height()), (1024, 1024));
        assert_eq!(
            icon.png().get(..8),
            Some([137, 80, 78, 71, 13, 10, 26, 10].as_slice())
        );
    }
}
