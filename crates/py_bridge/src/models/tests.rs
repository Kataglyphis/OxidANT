use super::*;

#[test]
fn every_offered_model_is_found_by_its_directory_and_no_other_is() {
    let offered = catalog();
    assert!(!offered.is_empty());
    for model in offered {
        assert_eq!(find(model.name().unwrap()), Ok(model.clone()));
    }
    let error = find("no-such-model").unwrap_err();
    assert_eq!(error.kind(), "lock");
    assert!(error.to_string().contains("no-such-model"), "{error}");
}

#[test]
fn a_model_that_cannot_be_fetched_names_its_kind_and_leaves_nothing() {
    let root = tempfile::tempdir().unwrap();
    let model = LockedModel {
        sha256: "0".repeat(64),
        file: "tiny.tar.xz".into(),
        url: "file:///no/such/tiny.tar.xz".into(),
    };
    assert_eq!(installed(&model, root.path()), None);
    let error = fetch(&model, root.path(), &AtomicBool::new(false), &mut |_, _| {}).unwrap_err();
    assert_eq!(error.kind(), "unreachable");
    assert_eq!(std::fs::read_dir(root.path()).unwrap().count(), 0);
}

#[test]
fn a_body_with_another_hash_is_refused_after_its_progress() {
    let root = tempfile::tempdir().unwrap();
    let archive = root.path().join("source.bin");
    std::fs::write(&archive, b"not the model").unwrap();
    let path = archive.display().to_string().replace('\\', "/");
    let model = LockedModel {
        sha256: "0".repeat(64),
        file: "tiny.tar.xz".into(),
        url: format!("file:///{}", path.trim_start_matches('/')),
    };
    let mut seen = Vec::new();
    let error = fetch(
        &model,
        &root.path().join("models"),
        &AtomicBool::new(false),
        &mut |bytes, total| seen.push((bytes, total)),
    )
    .unwrap_err();
    assert_eq!(error.kind(), "hash_mismatch");
    assert_eq!(seen.last(), Some(&(13, Some(13))));
}
