use std::io::{BufRead, BufReader, Read, Write};
use std::net::{TcpListener, TcpStream};
use std::thread;

use adt_tauri_host::bind_loopback_port;

const EMBEDDED_HTML: &str = include_str!("../../ui/dist/index.html");
const EMBEDDED_ICON: &[u8] = include_bytes!("../assets/icon.png");

fn valid_loopback_host(host: &str, port: u16) -> bool {
    let lower = host.trim().to_ascii_lowercase();
    lower == format!("127.0.0.1:{port}") || lower == format!("localhost:{port}")
}

fn valid_loopback_origin(origin: &str, port: u16) -> bool {
    let lower = origin.trim().to_ascii_lowercase();
    lower == format!("http://127.0.0.1:{port}") || lower == format!("http://localhost:{port}")
}

fn write_http(mut stream: TcpStream, status: &str, content_type: &str, body: &[u8]) {
    let header = format!(
        "HTTP/1.1 {status}\r\nContent-Type: {content_type}\r\nContent-Length: {}\r\nCache-Control: no-store\r\nConnection: close\r\n\r\n",
        body.len()
    );
    let _ = stream.write_all(header.as_bytes());
    let _ = stream.write_all(body);
    let _ = stream.flush();
}

fn handle_client(stream: TcpStream, port: u16) {
    let Ok(reader_stream) = stream.try_clone() else {
        return;
    };
    let mut reader = BufReader::new(reader_stream);
    let mut req_line = String::new();
    if reader.read_line(&mut req_line).is_err() || req_line.is_empty() {
        return;
    }
    let parts: Vec<&str> = req_line.split_whitespace().collect();
    if parts.len() < 2 {
        return;
    }
    let method = parts[0];
    let path = parts[1].split('?').next().unwrap_or(parts[1]);

    let mut content_len = 0_usize;
    let mut host_hdr: Option<String> = None;
    let mut origin_hdr: Option<String> = None;
    loop {
        let mut hline = String::new();
        if reader.read_line(&mut hline).is_err() || hline.trim().is_empty() {
            break;
        }
        if let Some((k, v)) = hline.split_once(':') {
            if k.eq_ignore_ascii_case("content-length") {
                content_len = v.trim().parse().unwrap_or(0);
            } else if k.eq_ignore_ascii_case("host") {
                host_hdr = Some(v.trim().to_string());
            } else if k.eq_ignore_ascii_case("origin") {
                origin_hdr = Some(v.trim().to_string());
            }
        }
    }

    if !host_hdr.as_deref().is_some_and(|h| valid_loopback_host(h, port)) {
        write_http(
            stream,
            "403 Forbidden",
            "application/json; charset=utf-8",
            b"{\"error\":\"Invalid Host header\"}",
        );
        return;
    }
    if let Some(origin) = origin_hdr.as_deref() {
        if !valid_loopback_origin(origin, port) {
            write_http(
                stream,
                "403 Forbidden",
                "application/json; charset=utf-8",
                b"{\"error\":\"Cross-origin request forbidden\"}",
            );
            return;
        }
    }

    let mut body = String::new();
    if content_len > 0 && content_len <= 16 * 1024 * 1024 {
        let mut buf = vec![0_u8; content_len];
        if reader.read_exact(&mut buf).is_ok() {
            body = String::from_utf8_lossy(&buf).to_string();
        }
    }

    if method == "GET" && (path == "/" || path == "/index.html") {
        write_http(
            stream,
            "200 OK",
            "text/html; charset=utf-8",
            EMBEDDED_HTML.as_bytes(),
        );
        return;
    }
    if method == "GET" && (path == "/icon.png" || path == "/favicon.ico") {
        write_http(stream, "200 OK", "image/png", EMBEDDED_ICON);
        return;
    }
    if method == "POST" {
        if path == "/api/shutdown" {
            write_http(stream, "200 OK", "application/json; charset=utf-8", b"{\"ok\":true}");
            return;
        }
        if let Some(cmd) = path.strip_prefix("/api/") {
            match rocket_cfd::dispatch::dispatch_api(cmd, &body) {
                Ok(json) => write_http(stream, "200 OK", "application/json; charset=utf-8", json.as_bytes()),
                Err(err) => {
                    let status = if err.starts_with("Unknown API command:") {
                        "404 Not Found"
                    } else {
                        "400 Bad Request"
                    };
                    write_http(
                        stream,
                        status,
                        "application/json; charset=utf-8",
                        serde_json::json!({ "__api_error": err }).to_string().as_bytes(),
                    );
                }
            }
            return;
        }
    }
    write_http(stream, "404 Not Found", "text/plain", b"Not Found");
}

/// Accept incoming loopback HTTP connections on listener.
pub fn run_accept_loop(listener: TcpListener) {
    let port = listener.local_addr().map_or(0, |a| a.port());
    for stream in listener.incoming().flatten() {
        thread::spawn(move || handle_client(stream, port));
    }
}

/// Serve embedded frontend and RPC APIs over loopback HTTP.
pub fn serve_headless(preferred_port: Option<u16>) -> Result<(), String> {
    let listener = bind_loopback_port(preferred_port).map_err(|e| e.to_string())?;
    let addr = listener.local_addr().map_err(|e| e.to_string())?;
    println!("READY http://{addr}/");
    let _ = std::io::stdout().flush();
    run_accept_loop(listener);
    Ok(())
}
