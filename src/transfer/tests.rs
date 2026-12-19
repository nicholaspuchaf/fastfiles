use super::*;
use std::time::{Duration, Instant};
fn fixture() -> (tempfile::TempDir, Store) {
    let dir = tempfile::tempdir().unwrap();
    let store = Store::new(dir.path().join("state"), dir.path().join("Trash"));
    (dir, store)
}
fn run(store: &Store, requests: Vec<Request>) -> Outcome {
    store.run(requests, &Control::default(), "Teste".into())
}
#[test]
fn copy_undo_redo_recovers_exact_bytes() {
    let (dir, store) = fixture();
    let a = dir.path().join("a");
    let b = dir.path().join("b # ç");
    fs::write(&a, "original").unwrap();
    let copy = run(&store, vec![Operation::Copy(a.clone(), b.clone()).into()]);
    // A lixeira registra o diretório canônico, que no Windows inclui o prefixo de caminho longo.
    let original = b.canonicalize().unwrap();
    fs::write(a, "later").unwrap();
    let undo = run(&store, copy.inverse);
    assert!(!b.exists());
    assert_eq!(store.trash.list().unwrap()[0].original, original);
    let redo = run(&store, undo.inverse);
    assert_eq!(fs::read(&b).unwrap(), b"original");
    assert!(store.trash.list().unwrap().is_empty());
    fs::write(&b, "changed").unwrap();
    assert_eq!(run(&store, redo.inverse).history.errors.len(), 1);
    assert_eq!(fs::read(b).unwrap(), b"changed");
    assert_eq!(store.history().unwrap().len(), 4);
}
#[test]
fn conflict_choices_and_undo() {
    for decision in [Choice::Replace, Choice::KeepBoth, Choice::Skip] {
        let (dir, store) = fixture();
        let a = dir.path().join("a");
        let b = dir.path().join("b");
        fs::write(&a, "new").unwrap();
        fs::write(&b, "old").unwrap();
        let c = Control::default();
        c.pause_or_resume();
        let control = c.clone();
        let worker = store.clone();
        let target = b.clone();
        let thread = std::thread::spawn(move || {
            worker.run(
                vec![Operation::Copy(a, target).into()],
                &control,
                "Test".into(),
            )
        });
        assert!(c.status().paused);
        c.pause_or_resume();
        let start = Instant::now();
        while c.status().conflict.is_none() {
            assert!(start.elapsed() < Duration::from_secs(3));
            std::thread::yield_now();
        }
        c.answer(decision, false);
        let outcome = thread.join().unwrap();
        assert_eq!(
            outcome.history.skipped,
            usize::from(decision == Choice::Skip)
        );
        assert_eq!(
            fs::read(&b).unwrap(),
            if decision == Choice::Replace {
                b"new"
            } else {
                b"old"
            }
        );
        if decision != Choice::Skip {
            assert!(run(&store, outcome.inverse).history.errors.is_empty());
        }
        assert_eq!(fs::read(b).unwrap(), b"old");
    }
}
#[test]
fn interrupted_copy_requires_review_and_skips_active_journal() {
    let (dir, store) = fixture();
    let source = dir.path().join("a");
    fs::write(&source, "contents").unwrap();
    let op = Operation::Copy(source.clone(), dir.path().join("b"));
    let mut journal = journal::Journal::start(&store, &[op.clone().into()]).unwrap();
    journal.before(0, &op).unwrap();
    assert!(store.interrupted().unwrap().is_empty());
    drop(journal);
    let item = store.interrupted().unwrap().pop().unwrap();
    assert!(item.retry.is_some());
    fs::write(&source, "changed contents").unwrap();
    assert!(store.interrupted().unwrap()[0].retry.is_none());
    store.dismiss(&item).unwrap();
    assert!(source.exists());
}

#[test]
fn batch_preview_handles_collisions_and_undo() {
    use crate::rename::RenamePlan;
    let (dir, store) = fixture();
    let sources = ["a.md", "b.md"].map(|n| dir.path().join(n));
    for path in &sources {
        fs::write(path, b"note").unwrap();
    }
    assert!(RenamePlan::new(&sources, "same{ext}", "", "")
        .operations()
        .is_err());
    let plan = RenamePlan::new(&sources, "{nome}-{n:03}{ext}", "", "");
    assert_eq!(plan.changes[1].1, dir.path().join("b-002.md"));
    assert!(sources.iter().all(|p| p.exists()));
    let result = run(
        &store,
        plan.operations()
            .unwrap()
            .into_iter()
            .map(Into::into)
            .collect(),
    );
    assert_eq!(result.history.completed, 2);
    assert!(plan.changes.iter().all(|(_, p)| p.exists()));
    assert_eq!(run(&store, result.inverse).history.completed, 2);
    assert!(sources.iter().all(|p| p.exists()));
}

#[test]
fn independent_jobs_continue_while_one_is_paused() {
    let (dir, store) = fixture();
    let paused = Control::default();
    paused.pause_or_resume();
    let control = paused.clone();
    let worker = store.clone();
    let first = dir.path().join("one");
    let op = Operation::NewFile(first.clone());
    let handle = std::thread::spawn(move || worker.run(vec![op.into()], &control, "Teste".into()));
    let result = run(
        &store,
        vec![Operation::NewFile(dir.path().join("two")).into()],
    );
    assert_eq!(result.history.completed, 1);
    assert!(!first.exists());
    paused.cancel();
    assert_eq!(handle.join().unwrap().history.cancelled, 1);
    assert!(!first.exists());
}
