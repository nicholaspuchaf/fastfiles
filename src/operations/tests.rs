use super::*;
use std::os::unix::fs::symlink;

#[test]
fn empty_files_and_duplicates_never_replace_contents() {
    let root = tempfile::tempdir().unwrap();
    let path = root.path().join("planilha.csv");
    Operation::NewFile(path.clone()).run().unwrap();
    assert_eq!(path.metadata().unwrap().len(), 0);
    fs::write(&path, b"original").unwrap();
    assert!(Operation::NewFile(path.clone()).run().is_err());
    Operation::Duplicate(path.clone()).run().unwrap();
    fs::write(&path, b"novo").unwrap();
    Operation::Duplicate(path).run().unwrap();
    assert_eq!(
        fs::read(root.path().join("planilha (cópia).csv")).unwrap(),
        b"original"
    );
    assert_eq!(
        fs::read(root.path().join("planilha (cópia 2).csv")).unwrap(),
        b"novo"
    );
}

#[test]
fn conflicts_leave_both_files_intact() {
    let directory = tempfile::tempdir().unwrap();
    let root = directory.path();
    let source = root.join("a");
    let target = root.join("b");
    fs::write(&source, "A").unwrap();
    fs::write(&target, "B").unwrap();
    for operation in [Operation::Copy, Operation::Rename, Operation::Move] {
        assert!(operation(source.clone(), target.clone()).run().is_err());
        assert_eq!(fs::read(&source).unwrap(), b"A");
        assert_eq!(fs::read(&target).unwrap(), b"B");
    }
}

#[test]
fn folder_copy_preserves_links_and_rejects_recursion() {
    let directory = tempfile::tempdir().unwrap();
    let root = directory.path();
    let source = root.join("original");
    let target = root.join("copy");
    Operation::Create(source.clone()).run().unwrap();
    fs::write(source.join("file"), "data").unwrap();
    symlink(".", source.join("loop")).unwrap();
    let nested = source.join("loop/nested");
    assert!(Operation::Copy(source.clone(), nested).run().is_err());
    Operation::Copy(source, target.clone()).run().unwrap();
    assert_eq!(fs::read(target.join("file")).unwrap(), b"data");
    assert_eq!(fs::read_link(target.join("loop")).unwrap(), Path::new("."));
}

#[test]
fn cancellation_halfway_discards_the_private_copy() {
    let directory = tempfile::tempdir().unwrap();
    let source = directory.path().join("source");
    let target = directory.path().join("target");
    let content = vec![17; 2_000_000];
    fs::write(&source, &content).unwrap();
    let mut staging = None;
    let result = Operation::Copy(source.clone(), target.clone()).execute(|progress| {
        if let Stage::Staging(path) = &progress.stage {
            staging = Some(path.clone());
        }
        if progress.stage == Stage::Copying && progress.bytes > 0 {
            assert!(progress.bytes < progress.total);
            return Err("cancelado".into());
        }
        Ok(())
    });
    assert_eq!(result.unwrap_err(), "cancelado");
    assert_eq!(fs::read(source).unwrap(), content);
    assert!(!target.exists());
    assert!(!staging.unwrap().exists());
}

#[test]
fn publication_never_replaces_a_late_arrival() {
    let directory = tempfile::tempdir().unwrap();
    let source = directory.path().join("source");
    let target = directory.path().join("target");
    fs::write(&source, b"original").unwrap();
    let result = Operation::Copy(source, target.clone()).execute(|progress| {
        if progress.stage == Stage::Publishing {
            fs::write(&target, b"concurrent").unwrap();
        }
        Ok(())
    });
    assert!(result.is_err());
    assert_eq!(fs::read(target).unwrap(), b"concurrent");
}

#[test]
fn broken_links_are_items_and_conflicts() {
    let directory = tempfile::tempdir().unwrap();
    let source = directory.path().join("source.png");
    let target = directory.path().join("target.png");
    symlink("missing", &source).unwrap();
    symlink("other", &target).unwrap();
    assert!(exists(&target).unwrap());
    assert!(Operation::Copy(source.clone(), target.clone())
        .run()
        .is_err());
    let free = keep_both(&source, &target).unwrap();
    assert_eq!(free.file_name().unwrap(), "target (cópia).png");
    Operation::Copy(source, free.clone()).run().unwrap();
    assert_eq!(fs::read_link(free).unwrap(), Path::new("missing"));
    assert_eq!(fs::read_link(target).unwrap(), Path::new("other"));
}

#[test]
fn verify_rejects_corruption_even_when_lengths_match() {
    let directory = tempfile::tempdir().unwrap();
    let source = directory.path().join("source");
    let target = directory.path().join("target");
    fs::write(&source, b"abc").unwrap();
    let mut staging = PathBuf::new();
    let result = Operation::Copy(source, target.clone()).execute(|progress| {
        match progress.stage {
            Stage::Staging(path) => staging = path,
            Stage::Verifying => fs::write(staging.join("item"), b"xyz").unwrap(),
            _ => {}
        }
        Ok(())
    });
    assert!(result.unwrap_err().contains("divergente"));
    assert!(!target.exists());
}

#[test]
fn source_changed_during_pause_is_never_published() {
    let directory = tempfile::tempdir().unwrap();
    let source = directory.path().join("source");
    let target = directory.path().join("target");
    fs::write(&source, b"before").unwrap();
    let result = Operation::Copy(source.clone(), target.clone()).execute(|progress| {
        if progress.stage == Stage::Publishing {
            fs::write(&source, b"after").unwrap();
        }
        Ok(())
    });
    assert!(result.is_err());
    assert!(!target.exists());
    assert_eq!(fs::read(source).unwrap(), b"after");
}

#[test]
fn cancellation_after_publication_preserves_both_files() {
    for during_removal in [false, true] {
        let root = tempfile::tempdir().unwrap();
        let source = root.path().join("source");
        let target = root.path().join("target");
        fs::write(&source, b"data").unwrap();
        // Exercitar o caminho EXDEV mesmo quando o teste só dispõe de um disco.
        let result = transfer::copy(&source, &target, true, &mut |progress| {
            if matches!(
                (during_removal, progress.stage),
                (true, Stage::RemovingSource(_)) | (false, Stage::Published)
            ) {
                return Err("cancelado".into());
            }
            Ok(())
        });
        assert_eq!(result.unwrap_err(), "cancelado");
        assert_eq!(fs::read(source).unwrap(), b"data");
        assert_eq!(fs::read(target).unwrap(), b"data");
        assert_eq!(root.path().read_dir().unwrap().count(), 2);
    }
}

#[test]
fn source_or_destination_changed_after_publication_stops_removal() {
    for edit_source in [false, true] {
        let root = tempfile::tempdir().unwrap();
        let source = root.path().join("source");
        let target = root.path().join("target");
        fs::write(&source, b"data").unwrap();
        let result = transfer::copy(&source, &target, true, &mut |progress| {
            if let Stage::RemovingSource(_) = progress.stage {
                fs::write(if edit_source { &source } else { &target }, b"edited").unwrap();
            }
            Ok(())
        });
        assert!(result.is_err());
        assert!(source.exists());
        assert!(target.exists());
    }
}

#[test]
fn verified_move_honors_hard_links_symlinks_and_logical_progress() {
    use std::os::unix::fs::MetadataExt;
    let root = tempfile::tempdir().unwrap();
    let source = root.path().join("source");
    let target = root.path().join("target");
    fs::create_dir_all(source.join("sub")).unwrap();
    let content = vec![255; 1_500_000];
    fs::write(source.join("file"), &content).unwrap();
    fs::hard_link(source.join("file"), source.join("sub/hard")).unwrap();
    symlink("../file", source.join("sub/soft")).unwrap();
    let mut last_bytes = 0;
    transfer::copy(&source, &target, true, &mut |progress| {
        assert!(progress.bytes >= last_bytes && progress.bytes <= progress.total);
        if progress.stage == Stage::Verifying {
            assert_eq!(progress.bytes, progress.total);
        }
        last_bytes = progress.bytes;
        Ok(())
    })
    .unwrap();
    assert!(!source.exists());
    assert_eq!(last_bytes, 3_000_000);
    assert_eq!(fs::read(target.join("sub/soft")).unwrap(), content);
    assert_eq!(
        target.join("file").metadata().unwrap().ino(),
        target.join("sub/hard").metadata().unwrap().ino()
    );
}

#[test]
fn operation_json_roundtrips_non_utf8_names() {
    use std::os::unix::ffi::OsStringExt;
    let source = PathBuf::from(std::ffi::OsString::from_vec(vec![b'/', 0xff]));
    let operation = Operation::Move(source, PathBuf::from("/target"));
    let serialized = serde_json::to_vec(&operation).unwrap();
    assert_eq!(
        serde_json::from_slice::<Operation>(&serialized).unwrap(),
        operation
    );
}

#[test]
fn real_cross_device_move_publishes_before_retiring_the_source() {
    let disk = tempfile::tempdir_in(Path::new(env!("CARGO_MANIFEST_DIR")).join("target")).unwrap();
    let memory = tempfile::tempdir().unwrap();
    if disk.path().metadata().unwrap().dev() == memory.path().metadata().unwrap().dev() {
        return;
    }
    let source = disk.path().join("original");
    let target = memory.path().join("transfer");
    fs::create_dir(&source).unwrap();
    fs::write(source.join("file"), b"payload").unwrap();
    symlink("file", source.join("link")).unwrap();
    let mut published = false;
    let mut removing = false;
    Operation::Move(source.clone(), target.clone())
        .execute(|progress| {
            match progress.stage {
                Stage::Published => {
                    assert_eq!(fs::read(target.join("link")).unwrap(), b"payload");
                    assert!(source.exists());
                    published = true;
                }
                Stage::RemovingSource(location) => {
                    assert!(published && source.exists());
                    assert!(location.starts_with(disk.path()));
                    removing = true;
                }
                _ => {}
            }
            Ok(())
        })
        .unwrap();
    assert!(removing);
    assert!(!source.exists());
    assert!(target.join("link").is_symlink());
    assert_eq!(fs::read(target.join("file")).unwrap(), b"payload");
}

#[test]
fn locked_source_survives_retirement_and_is_restored() {
    let root = tempfile::tempdir().unwrap();
    let source = root.path().join("source");
    let target = root.path().join("target");
    fs::write(&source, b"busy").unwrap();
    let guard = fs::File::open(&source).unwrap();
    guard.try_lock().unwrap();
    let result = transfer::copy(&source, &target, true, &mut |_| Ok(()));
    assert!(result.is_err());
    assert_eq!(fs::read(&source).unwrap(), b"busy");
    assert_eq!(fs::read(&target).unwrap(), b"busy");
}

#[test]
fn read_only_folders_keep_permissions_and_staging_is_cleaned_on_cancel() {
    use std::os::unix::fs::PermissionsExt;
    let root = tempfile::tempdir().unwrap();
    let source = root.path().join("source");
    let target = root.path().join("copy");
    fs::create_dir(&source).unwrap();
    fs::write(source.join("file"), b"content").unwrap();
    fs::set_permissions(&source, fs::Permissions::from_mode(0o555)).unwrap();
    let operation = Operation::Copy(source.clone(), target.clone());
    let result = operation.execute(|progress| {
        if progress.stage == Stage::Publishing {
            return Err("cancelado".into());
        }
        Ok(())
    });
    assert_eq!(result.unwrap_err(), "cancelado");
    assert_eq!(fs::read_dir(root.path()).unwrap().count(), 1);
    operation.run().unwrap();
    assert_eq!(target.metadata().unwrap().mode() & 0o777, 0o555);
    for folder in [source, target] {
        fs::set_permissions(folder, fs::Permissions::from_mode(0o700)).unwrap();
    }
}

#[test]
fn staging_replacement_does_not_redirect_writes_or_cleanup() {
    let root = tempfile::tempdir().unwrap();
    let source = root.path().join("source");
    let target = root.path().join("target");
    let unrelated = root.path().join("unrelated");
    let mut replaced = PathBuf::new();
    fs::write(&source, "original").unwrap();
    let result = Operation::Copy(source, target.clone()).execute(|progress| {
        if let Stage::Staging(staging) = progress.stage {
            fs::rename(&staging, &unrelated).unwrap();
            fs::create_dir(&staging).unwrap();
            fs::write(staging.join("keep"), "externo").unwrap();
            replaced = staging;
        }
        Ok(())
    });
    assert!(result.is_err());
    assert_eq!(
        fs::read_to_string(replaced.join("keep")).unwrap(),
        "externo"
    );
    assert!(!replaced.join("item").exists());
    assert!(!target.exists());
}
