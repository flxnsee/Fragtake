use std::process::Command;

fn cli() -> Command {
    Command::new(env!("CARGO_BIN_EXE_fragtake-demo"))
}

#[test]
fn requires_one_path() {
    for args in [vec![], vec!["one.dem", "two.dem"]] {
        let result = cli().args(args).output().unwrap();
        assert!(!result.status.success());
        assert!(result.stdout.is_empty());
        assert!(String::from_utf8_lossy(&result.stderr).contains("Usage"));
    }
}

#[test]
fn rejects_non_demo_input() {
    let result = cli().arg("Cargo.toml").output().unwrap();
    assert!(!result.status.success());
    assert!(result.stdout.is_empty());
    assert!(String::from_utf8_lossy(&result.stderr).contains("Source 2"));
}

#[test]
fn rejects_truncated_header() {
    let path = std::env::temp_dir().join(format!("fragtake-{}.dem", std::process::id()));
    let mut file = std::fs::File::create_new(&path).unwrap();
    std::io::Write::write_all(&mut file, b"PBDEMS2\0").unwrap();
    drop(file);
    let result = cli().arg(&path).output().unwrap();
    std::fs::remove_file(path).unwrap();
    assert!(!result.status.success());
    assert!(result.stdout.is_empty());
}

#[test]
#[ignore = "requires the pinned local demo"]
fn sample_index() {
    let result = cli()
        .arg(std::env::var_os("FRAGTAKE_SAMPLE").unwrap())
        .output()
        .unwrap();
    assert!(result.status.success());
    let data: serde_json::Value = serde_json::from_slice(&result.stdout).unwrap();
    assert_eq!(data["round_starts"].as_array().unwrap().len(), 10);
    assert_eq!(data["deaths"].as_array().unwrap().len(), 73);
    assert_eq!(data["deaths"][0]["tick"], 3086);
    assert_eq!(data["deaths"][0]["attacker"], 0);
    assert_eq!(data["deaths"][0]["victim"], 8);
    assert_eq!(data["deaths"][0]["headshot"], true);
}
