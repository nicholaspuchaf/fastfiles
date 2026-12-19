#![cfg(windows)]
use rustfiles::{
    operations::Operation,
    transfer::{Control, Store},
};
use std::fs;

#[test]
fn copy_directory_and_preserve_conflict() {
    let temp = tempfile::tempdir().unwrap();
    let source = temp.path().join("Imagens ç");
    let target = temp.path().join("Destino");
    fs::create_dir(&source).unwrap();
    fs::write(source.join("á.txt"), "original").unwrap();
    Operation::Copy(source.clone(), target.clone())
        .run()
        .unwrap();
    let saved = target.join("á.txt");
    assert_eq!(fs::read_to_string(&saved).unwrap(), "original");
    fs::write(&saved, "manter").unwrap();
    assert!(Operation::Rename(source.join("á.txt"), saved.clone())
        .run()
        .is_err());
    assert_eq!(fs::read_to_string(saved).unwrap(), "manter");
}
#[test]
fn trash_round_trip() {
    let temp = tempfile::tempdir().unwrap();
    let path = temp.path().join("ação.txt");
    fs::write(&path, "teste").unwrap();
    let store = Store::new(temp.path().join("jobs"), temp.path().join("trash"));
    let deleted = store.run(
        vec![Operation::Trash(path.clone()).into()],
        &Control::default(),
        "trash".into(),
    );
    assert!(
        deleted.history.errors.is_empty(),
        "{:?}",
        deleted.history.errors
    );
    assert!(!path.exists());
    assert_eq!(store.trash.list().unwrap().len(), 1);
    let restored = store.run(deleted.inverse, &Control::default(), "restore".into());
    assert!(
        restored.history.errors.is_empty(),
        "{:?}",
        restored.history.errors
    );
    assert_eq!(fs::read_to_string(path).unwrap(), "teste");
}
