use std::{fs, process::Command};

#[test]
fn benchmark_reports_warmup_and_eleven_samples() {
    let root = tempfile::tempdir().unwrap();
    for count in [0, 100] {
        for i in 0..count {
            fs::File::create(root.path().join(format!("item-{i}"))).unwrap();
        }
        let output = Command::new(env!("CARGO_BIN_EXE_rustfiles"))
            .arg("--bench")
            .arg(root.path())
            .output()
            .unwrap();
        assert!(output.status.success());
        let csv = String::from_utf8(output.stdout).unwrap();
        let mut lines = csv.lines();
        assert_eq!(lines.next(), Some("rodada,itens,primeiro_lote_ms,total_ms"));
        let mut samples = vec![];
        for round in 0..=11 {
            let fields: Vec<_> = lines.next().unwrap().split(',').collect();
            assert_eq!(fields.len(), 4);
            assert_eq!(fields[0], round.to_string());
            assert_eq!(fields[1], count.to_string());
            let total = fields[3].parse::<f64>().unwrap();
            assert!(total.is_finite() && total >= 0.);
            if count == 0 {
                assert!(fields[2].is_empty());
            } else {
                assert!(fields[2].parse::<f64>().unwrap() <= total);
            }
            if round > 0 {
                samples.push(total);
            }
        }
        assert!(lines.next().is_none());
        samples.sort_by(f64::total_cmp);
        assert!(String::from_utf8(output.stderr)
            .unwrap()
            .contains(&format!("{:.3} ms", samples[5])));
    }
}

#[test]
fn benchmark_fails_on_missing_directory() {
    let root = tempfile::tempdir().unwrap();
    let output = Command::new(env!("CARGO_BIN_EXE_rustfiles"))
        .arg("--bench")
        .arg(root.path().join("missing"))
        .output()
        .unwrap();
    assert!(!output.status.success());
    assert!(!output.stderr.is_empty());
}
