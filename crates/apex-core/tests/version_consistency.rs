use std::fs;
use std::path::Path;

const VERSION: &str = env!("CARGO_PKG_VERSION");

#[test]
fn host_version_is_aligned_across_packaging() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");

    let plist = fs::read_to_string(root.join("platforms/macos/packaging/Info.plist")).unwrap();
    let key = "<key>CFBundleShortVersionString</key>";
    let value = plist
        .find(key)
        .map(|index| &plist[index + key.len()..])
        .expect("macOS Info.plist has a short version string");
    assert!(
        value
            .trim_start()
            .starts_with(&format!("<string>{VERSION}</string>")),
        "macOS bundle version must match Cargo package version {VERSION}"
    );

    let gradle = fs::read_to_string(root.join("platforms/android/app/build.gradle.kts")).unwrap();
    assert!(
        gradle.contains(&format!("versionName = \"{VERSION}\"")),
        "Android versionName must match Cargo package version {VERSION}"
    );
}
