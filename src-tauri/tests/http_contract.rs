use serde_json::Value;
use std::io::{BufRead, BufReader, Read, Write};
use std::net::TcpStream;
use std::process::{Child, ChildStdout, Command, Stdio};

struct Server {
    child: Child,
    port: u16,
    _stdout: BufReader<ChildStdout>,
}

impl Drop for Server {
    fn drop(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

fn start_server() -> Server {
    let mut child = Command::new(env!("CARGO_BIN_EXE_rocket_sizer_desktop"))
        .arg("--headless-server")
        .stdout(Stdio::piped())
        .spawn()
        .expect("binary starts");
    let mut stdout = BufReader::new(child.stdout.take().expect("stdout is piped"));
    let mut line = String::new();
    while !line.starts_with("READY ") {
        line.clear();
        assert!(
            stdout.read_line(&mut line).expect("stdout is readable") > 0,
            "server exited before READY"
        );
    }
    let port = line
        .trim()
        .trim_end_matches('/')
        .rsplit(':')
        .next()
        .and_then(|p| p.parse().ok())
        .expect("READY url ends with a port");
    Server {
        child,
        port,
        _stdout: stdout,
    }
}

fn request(
    port: u16,
    method: &str,
    path: &str,
    host: &str,
    origin: Option<&str>,
    body: &str,
) -> (u16, String) {
    let mut stream = TcpStream::connect(("127.0.0.1", port)).expect("connects");
    let origin_line = origin.map_or(String::new(), |o| format!("Origin: {o}\r\n"));
    let head = format!(
        "{method} {path} HTTP/1.1\r\nHost: {host}\r\n{origin_line}Content-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
        body.len()
    );
    stream.write_all(head.as_bytes()).expect("head is sent");
    stream.write_all(body.as_bytes()).expect("body is sent");
    let mut raw = Vec::new();
    stream.read_to_end(&mut raw).expect("response is read");
    let text = String::from_utf8_lossy(&raw).to_string();
    let status = text
        .split_whitespace()
        .nth(1)
        .and_then(|s| s.parse().ok())
        .unwrap_or(0);
    let payload = text
        .split_once("\r\n\r\n")
        .map_or(String::new(), |(_, b)| b.to_string());
    (status, payload)
}

#[test]
fn http_contract_01_root_serves_html() {
    let srv = start_server();
    let host = format!("127.0.0.1:{}", srv.port);
    let (status, body) = request(srv.port, "GET", "/", &host, None, "");
    assert_eq!(status, 200);
    assert!(body.contains("<html"));
}

#[test]
fn http_contract_02_app_js_served() {
    let srv = start_server();
    let host = format!("127.0.0.1:{}", srv.port);
    let (status, body) = request(srv.port, "GET", "/app.js", &host, None, "");
    assert_eq!(status, 200);
    assert!(
        body.len() > 100_000 && body.contains("RocketSizer"),
        "expected valid /app.js bundle, got {} bytes",
        body.len()
    );
}

#[test]
fn http_contract_03_heritage_vehicles_length() {
    let expected: Vec<Value> = serde_json::from_str(include_str!("../src/core/data/vehicles.json"))
        .expect("vehicles catalog json parses");
    let srv = start_server();
    let host = format!("127.0.0.1:{}", srv.port);
    let (status, body) = request(
        srv.port,
        "POST",
        "/api/get_heritage_vehicles",
        &host,
        None,
        "{}",
    );
    assert_eq!(status, 200);
    let actual: Vec<Value> = serde_json::from_str(&body).expect("response is json array");
    assert_eq!(actual.len(), expected.len());
}

#[test]
fn http_contract_04_heritage_engines_length() {
    let expected: Vec<Value> = serde_json::from_str(include_str!("../src/core/data/engines.json"))
        .expect("engines catalog json parses");
    let srv = start_server();
    let host = format!("127.0.0.1:{}", srv.port);
    let (status, body) = request(
        srv.port,
        "POST",
        "/api/get_heritage_engines",
        &host,
        None,
        "{}",
    );
    assert_eq!(status, 200);
    let actual: Vec<Value> = serde_json::from_str(&body).expect("response is json array");
    assert_eq!(actual.len(), expected.len());
}

#[test]
fn http_contract_05_validate_heritage_models_entries() {
    let srv = start_server();
    let host = format!("127.0.0.1:{}", srv.port);
    let (status, body) = request(
        srv.port,
        "POST",
        "/api/validate_heritage_models",
        &host,
        None,
        "{}",
    );
    assert_eq!(status, 200);
    let parsed_json: Value = serde_json::from_str(&body).expect("response is json object");
    let entries = parsed_json
        .get("entries")
        .and_then(|v| v.as_array())
        .expect("entries is json array");
    assert!(!entries.is_empty());
}

#[test]
fn http_contract_06_unknown_command_keeps_server_alive() {
    let srv = start_server();
    let host = format!("127.0.0.1:{}", srv.port);
    let (status, body) = request(srv.port, "POST", "/api/no_such_command", &host, None, "{}");
    assert_eq!(status, 404, "expected 404 Not Found, got {status}: {body}");
    assert!(body.contains("__api_error"), "got body: {body}");
    let (next_status, _) = request(srv.port, "GET", "/", &host, None, "");
    assert_eq!(next_status, 200);
}

#[test]
fn http_contract_07_malformed_json_keeps_server_alive() {
    let srv = start_server();
    let host = format!("127.0.0.1:{}", srv.port);
    let (status, body) = request(
        srv.port,
        "POST",
        "/api/evaluate_manual_architecture",
        &host,
        None,
        "not json",
    );
    assert_eq!(status, 400, "expected 400 Bad Request, got {status}: {body}");
    assert!(body.contains("__api_error"), "got body: {body}");
    let (next_status, _) = request(srv.port, "GET", "/", &host, None, "");
    assert_eq!(next_status, 200);
}

#[test]
fn http_contract_08_foreign_origin_api_forbidden() {
    let srv = start_server();
    let host = format!("127.0.0.1:{}", srv.port);
    let (status, _) = request(
        srv.port,
        "POST",
        "/api/get_heritage_engines",
        &host,
        Some("http://evil.example"),
        "{}",
    );
    assert_eq!(status, 403);
}

#[test]
fn http_contract_09_foreign_origin_shutdown_forbidden() {
    let srv = start_server();
    let host = format!("127.0.0.1:{}", srv.port);
    let (status, _) = request(
        srv.port,
        "POST",
        "/api/shutdown",
        &host,
        Some("http://evil.example"),
        "{}",
    );
    assert_eq!(status, 403);
    let (next_status, _) = request(srv.port, "GET", "/", &host, None, "");
    assert_eq!(next_status, 200);
}

#[test]
fn http_contract_10_foreign_host_forbidden() {
    let srv = start_server();
    let (status, _) = request(srv.port, "GET", "/", "evil.example", None, "");
    assert_eq!(status, 403);
}

#[test]
fn http_contract_11_same_origin_api_allowed() {
    let srv = start_server();
    let host = format!("127.0.0.1:{}", srv.port);
    let origin = format!("http://127.0.0.1:{}", srv.port);
    let (status, _) = request(
        srv.port,
        "POST",
        "/api/get_heritage_engines",
        &host,
        Some(&origin),
        "{}",
    );
    assert_eq!(status, 200);
}
