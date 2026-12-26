use std::collections::BTreeMap;
use std::fs;

#[cfg(unix)]
use super::super::install_from_archive_with_root;
use super::super::{
    Catalog, CatalogExtension, ExtensionManifest, InstalledExtension, InstalledState,
    load_installed_state, save_installed_state, select_latest, validate_compatibility,
    validate_manifest,
};
use super::{catalog_version, temp_dir};

#[test]
fn installed_state_round_trips() {
    let root = temp_dir("state");
    let mut state = InstalledState { schema: 1, extensions: BTreeMap::new() };
    state.extensions.insert(
        "probe".to_string(),
        InstalledExtension {
            version: "0.1.0".to_string(),
            description: "Probe extension".to_string(),
            capabilities: BTreeMap::from([("session_trash".to_string(), 1)]),
        },
    );

    save_installed_state(&root, &state).unwrap();
    let loaded = load_installed_state(&root).unwrap();

    assert_eq!(loaded.extensions["probe"].version, "0.1.0");
    assert_eq!(loaded.extensions["probe"].description, "Probe extension");
    assert_eq!(loaded.extensions["probe"].capabilities.get("session_trash"), Some(&1));
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn catalog_and_manifest_validate_capability_versions() {
    let target = super::super::target_triple().unwrap();
    let mut versions = BTreeMap::new();
    let mut compatible = catalog_version(&target, "0.2.10", 2, "compatible");
    compatible.capabilities.insert("session_trash".into(), 1);
    compatible.capabilities.insert("future_slot".into(), 1);
    versions.insert("0.1.0".into(), compatible);
    let mut unsupported = catalog_version(&target, "0.2.10", 2, "unsupported");
    unsupported.capabilities.insert("session_trash".into(), 2);
    versions.insert("0.2.0".into(), unsupported);
    let mut extensions = BTreeMap::new();
    extensions.insert("alttrash".into(), CatalogExtension { description: String::new(), versions });
    let catalog = Catalog { schema: 1, extensions };

    let selected = select_latest("alttrash", &catalog).unwrap();
    assert_eq!(selected.version, "0.1.0");
    assert_eq!(selected.capabilities.get("session_trash"), Some(&1));

    let manifest: ExtensionManifest = serde_json::from_str(
        r#"{"name":"alttrash","version":"0.1.0","protocol":2,"min_recall":"0.2.10","capabilities":{"session_trash":1,"future_slot":1}}"#,
    )
    .unwrap();
    validate_manifest("alttrash", "0.1.0", 2, "0.2.10", None, &selected.capabilities, &manifest)
        .unwrap();
    assert!(
        validate_manifest("alttrash", "0.1.0", 2, "0.2.10", None, &BTreeMap::new(), &manifest)
            .is_err()
    );
    for bad in [
        r#"{"name":"alttrash","version":"0.1.0","protocol":2,"min_recall":"0.2.10","capabilities":{"session_trash":0}}"#,
        r#"{"name":"alttrash","version":"0.1.0","protocol":2,"min_recall":"0.2.10","capabilities":{"session_trash":2}}"#,
        r#"{"name":"alttrash","version":"0.1.0","protocol":2,"min_recall":"0.2.10","capabilities":{"Bad-Name":1}}"#,
    ] {
        let bad_manifest: ExtensionManifest = serde_json::from_str(bad).unwrap();
        assert!(validate_compatibility(&bad_manifest).is_err(), "{bad}");
    }
}

#[cfg(unix)]
#[test]
fn archive_install_persists_capabilities_and_rejects_invalid_capability_manifests() {
    let root = tempfile::tempdir().unwrap();
    let archive_path = root.path().join("alttrash.tar.gz");
    let build_archive = |manifest: serde_json::Value| {
        let script = format!(
            "#!/bin/sh\nif [ \"$1\" = --recall-extension-manifest ]; then\nprintf '%s' '{manifest}'\nfi\n"
        );
        let encoder = flate2::write::GzEncoder::new(Vec::new(), flate2::Compression::default());
        let mut archive = tar::Builder::new(encoder);
        let mut header = tar::Header::new_gnu();
        header.set_size(script.len() as u64);
        header.set_mode(0o755);
        header.set_cksum();
        archive.append_data(&mut header, "recall-alttrash", script.as_bytes()).unwrap();
        let bytes = archive.into_inner().unwrap().finish().unwrap();
        fs::write(&archive_path, bytes).unwrap();
    };

    build_archive(serde_json::json!({
        "name": "alttrash",
        "version": "0.1.0",
        "protocol": 2,
        "min_recall": "0.2.10",
        "capabilities": { "session_trash": 2 }
    }));
    assert!(install_from_archive_with_root(root.path(), "alttrash", &archive_path, None).is_err());
    assert!(!load_installed_state(root.path()).unwrap().extensions.contains_key("alttrash"));

    build_archive(serde_json::json!({
        "name": "alttrash",
        "version": "0.1.0",
        "protocol": 2,
        "min_recall": "0.2.10",
        "capabilities": { "session_trash": 1 }
    }));
    install_from_archive_with_root(root.path(), "alttrash", &archive_path, None).unwrap();
    let state = load_installed_state(root.path()).unwrap();
    assert_eq!(state.extensions["alttrash"].capabilities.get("session_trash"), Some(&1));
}
