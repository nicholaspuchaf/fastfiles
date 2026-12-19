use super::*;

// As sete amostras contêm docs/sample.txt. O ZIP externo mantém a ISO pequena.
#[test]
fn all_formats() {
    let dir = tempfile::tempdir().unwrap();
    let bundle = dir.path().join("archives.zip");
    fs::write(&bundle, include_bytes!("../../tests/archives.zip")).unwrap();
    let samples = extract(&bundle, &[], dir.path(), false, "").unwrap();
    let mut failures = vec![];
    for ext in ["zip", "tar", "tar.gz", "tar.zst", "rar", "7z", "iso"] {
        let archive = samples.join(format!("sample.{ext}"));
        let check = || -> Result<()> {
            let (entries, _) = list(&archive, &archive, true, true)?;
            let file = entries.iter().find(|e| !e.is_dir).ok_or("missing file")?;
            assert_eq!(file.size, 10);
            verify(&archive, "")?;
            let dest = tempfile::tempdir()?;
            let out = extract(
                &archive,
                std::slice::from_ref(&file.path),
                dest.path(),
                true,
                "",
            )?;
            assert_eq!(fs::read(out)?, b"Rustfiles\n");
            Ok(())
        };
        if let Err(e) = check() {
            failures.push(format!("{ext} {e}"))
        }
    }
    assert!(failures.is_empty(), "{failures:?}");
}

#[test]
fn zip_password_selection_and_progress() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path();
    let docs = root.join("ação");
    fs::create_dir_all(docs.join("empty")).unwrap();
    fs::write(docs.join("a.txt"), "conteúdo").unwrap();
    fs::write(docs.join("b.txt"), "outro").unwrap();
    let progress = std::cell::Cell::new(0);
    let archive = compress(&[docs], root, "senha", |n| {
        assert!(n >= progress.get());
        progress.set(n)
    })
    .unwrap();
    assert_eq!(progress.get(), 100);
    let (entries, encrypted) = list(&archive, &archive.join("ação"), false, true).unwrap();
    assert!(encrypted);
    assert_eq!(entries.len(), 3);
    assert!(verify(&archive, "wrong").is_err());
    let dest = tempfile::tempdir().unwrap();
    assert!(extract(&archive, &[], dest.path(), false, "wrong").is_err());
    assert_eq!(dest.path().read_dir().unwrap().count(), 0);
    let path = archive.join("ação/a.txt");
    let out = extract(&archive, &[path], dest.path(), false, "senha").unwrap();
    assert_eq!(fs::read_to_string(out.join("a.txt")).unwrap(), "conteúdo");
    assert_eq!(out.read_dir().unwrap().count(), 1);
    let second = extract(&archive, &[], dest.path(), false, "senha").unwrap();
    assert!(second.join("ação/empty").is_dir());
    assert!(extract(&archive, &[], dest.path(), false, "senha").is_err());
}

#[test]
fn unsafe_entries_and_limits() {
    for path in [
        "/absolute",
        "../x",
        "a/../../x",
        "C:/boot",
        "a\\..\\b",
        "\\\\server",
        "a:b",
        "nul.txt",
        "com1",
        "a. ",
        "dir//x",
    ] {
        assert!(relative(path).is_err(), "{path}");
    }
    assert!(Scan::default().begin("a", false, MAX_BYTES + 1).is_err());
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path();
    let archive = root.join("evil.zip");
    let mut writer = zip::ZipWriter::new(File::create(&archive).unwrap());
    writer
        .start_file("ok", zip::write::SimpleFileOptions::default())
        .unwrap();
    writer.write_all(b"test").unwrap();
    writer
        .start_file("../escaped", zip::write::SimpleFileOptions::default())
        .unwrap();
    writer.finish().unwrap();
    assert!(extract(&archive, &[], root, false, "").is_err());
    assert_eq!(root.read_dir().unwrap().count(), 1);
}

#[test]
fn links_and_corrupted_payload_leave_no_output() {
    let dir = tempfile::tempdir().unwrap();
    let archive = dir.path().join("sample.zip");
    let options =
        zip::write::SimpleFileOptions::default().compression_method(zip::CompressionMethod::Stored);
    let mut writer = zip::ZipWriter::new(File::create(&archive).unwrap());
    writer.add_symlink("link", "../outside", options).unwrap();
    writer.finish().unwrap();
    assert!(extract(&archive, &[], dir.path(), false, "").is_err());
    let mut writer = zip::ZipWriter::new(File::create(&archive).unwrap());
    writer.start_file("file", options).unwrap();
    writer.write_all(b"original").unwrap();
    writer.finish().unwrap();
    let mut bytes = fs::read(&archive).unwrap();
    let start = bytes.windows(8).position(|w| w == b"original").unwrap();
    bytes[start] ^= 1;
    fs::write(&archive, bytes).unwrap();
    assert!(verify(&archive, "").is_err());
    assert!(extract(&archive, &[], dir.path(), false, "").is_err());
    assert_eq!(dir.path().read_dir().unwrap().count(), 1);
}

#[test]
fn create_verify_extract_all_formats() {
    let work = tempfile::tempdir().unwrap();
    let dir = work.path().join("docs");
    fs::create_dir_all(dir.join("empty")).unwrap();
    let bytes = b"rustfiles".repeat(4096);
    fs::write(dir.join("data.txt"), &bytes).unwrap();
    let mut failures = vec![];
    for format in Format::ALL {
        let check = || -> Result<()> {
            let archive = compress_as(format, std::slice::from_ref(&dir), work.path(), "", |_| {})?;
            if !matches!(format, Format::Tar | Format::Iso)
                && archive.metadata()?.len() >= bytes.len() as u64
            {
                return Err("data stored without compression".into());
            }
            let dest = tempfile::tempdir()?;
            let out = extract(&archive, &[], dest.path(), false, "")?;
            let (members, _) = list(&archive, &archive, true, true)?;
            let file = members.iter().find(|e| !e.is_dir).ok_or("missing member")?;
            let path = out.join(file.path.strip_prefix(&archive)?);
            if fs::read(path)? != bytes {
                return Err("different bytes".into());
            }
            if !members
                .iter()
                .any(|e| e.is_dir && e.name.eq_ignore_ascii_case("empty"))
            {
                return Err("missing empty directory".into());
            }
            assert!(
                compress_as(format, std::slice::from_ref(&dir), work.path(), "", |_| {}).is_err()
            );
            Ok(())
        };
        if let Err(e) = check() {
            failures.push(format!("{format:?}: {e}"))
        }
    }
    assert!(failures.is_empty(), "{failures:?}");
}
