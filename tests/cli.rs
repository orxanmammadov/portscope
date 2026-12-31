use std::io::{BufRead, BufReader};
use std::net::TcpListener;
use std::process::{Command, Stdio};

fn cli() -> Command {
    let mut command = Command::new(env!("CARGO_BIN_EXE_portscope"));
    command.env("NO_COLOR", "1");
    command
}

#[test]
fn reports_a_live_listener_and_its_owner() {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let port = listener.local_addr().unwrap().port();
    let result = cli()
        .arg(port.to_string())
        .args(["--json", "--check"])
        .output()
        .unwrap();
    assert_eq!(result.status.code(), Some(1), "{:?}", result);
    let rows: Vec<serde_json::Value> = serde_json::from_slice(&result.stdout).unwrap();
    assert!(rows.iter().all(|r| r["port"] == port));
    assert!(
        rows.iter().any(|r| r["pid"] == std::process::id()
            && r["address"] == "127.0.0.1"
            && r["status"] == "LISTENING"
            && r["process"].as_str().is_some_and(|s| !s.is_empty())
            && r["path"].as_str().is_some_and(|s| s.contains("cli"))),
        "{rows:?}"
    );
    let text = cli().arg(port.to_string()).output().unwrap();
    assert!(text.status.success());
    let table = String::from_utf8(text.stdout).unwrap();
    assert!(table.contains("is in use") && table.contains("LISTENING"));
    assert!(!table.contains('\x1b'));
}

#[test]
fn rejects_invalid_arguments() {
    for args in [
        vec!["0"],
        vec!["65536"],
        vec!["3010-3000"],
        vec!["3000-"],
        vec!["0-10"],
        vec!["3000", "http"],
        vec!["--check"],
        vec!["3000", "--watch", "--check"],
    ] {
        let result = cli().args(args).output().unwrap();
        assert_eq!(result.status.code(), Some(2));
        assert!(result.stdout.is_empty());
    }
}

#[test]
fn watch_tracks_a_listener_closing() {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let port = listener.local_addr().unwrap().port().to_string();
    let mut child = cli()
        .args([&port, "--watch", "--json"])
        .stdout(Stdio::piped())
        .spawn()
        .unwrap();
    let mut lines = BufReader::new(child.stdout.take().unwrap()).lines();
    let first = lines.next();
    drop(listener);
    let second = lines.next();
    let _ = child.kill();
    child.wait().unwrap();
    let initial: Vec<serde_json::Value> = serde_json::from_str(&first.unwrap().unwrap()).unwrap();
    assert!(initial.iter().any(|r| r["pid"] == std::process::id()));
    let later: Vec<serde_json::Value> = serde_json::from_str(&second.unwrap().unwrap()).unwrap();
    assert!(!later.iter().any(|r| r["pid"] == std::process::id()));
    if later.is_empty() {
        let result = cli().args([&port, "--check", "--json"]).output().unwrap();
        assert!(result.status.success());
        assert_eq!(String::from_utf8(result.stdout).unwrap().trim(), "[]");
    }
}

#[test]
fn looks_up_several_ports_and_ranges() {
    let first = TcpListener::bind("127.0.0.1:0").unwrap();
    let second = TcpListener::bind("127.0.0.1:0").unwrap();
    let ports = [&first, &second].map(|l| l.local_addr().unwrap().port());
    let range = format!("{}-{}", ports[1], ports[1]);
    let result = cli()
        .args([&ports[0].to_string(), &range, "--json", "--check"])
        .output()
        .unwrap();
    assert_eq!(result.status.code(), Some(1), "{result:?}");
    let rows: Vec<serde_json::Value> = serde_json::from_slice(&result.stdout).unwrap();
    for port in ports {
        assert!(rows.iter().any(|r| r["port"] == port), "{rows:?}");
    }
    let text = cli()
        .args([&ports[0].to_string(), &ports[1].to_string()])
        .output()
        .unwrap();
    let table = String::from_utf8(text.stdout).unwrap();
    assert!(table.contains("2 in use, of ports"), "{table}");
}

#[test]
fn release_binary_keeps_its_command_name() {
    let output = cli().arg("--version").output().unwrap();
    assert!(output.status.success());
    assert_eq!(
        String::from_utf8(output.stdout).unwrap().trim(),
        concat!("portscope ", env!("CARGO_PKG_VERSION"))
    );
}
