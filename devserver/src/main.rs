//! Test-only server: serves the real interface and the real engine on 127.0.0.1,
//! so the software can be tested in a browser without opening its window.
//! Usage: `turingcheck-devserver <port> <ui-folder> <data-folder>`.

use turingcheck_core::api::{dispatch, Ctx};
use serde_json::{json, Value};
use std::fs;
use std::path::{Path, PathBuf};
use tiny_http::{Header, Method, Response, Server};

/// Returns the content type of a static file.
fn mime(path: &Path) -> &'static str {
    match path.extension().and_then(|e| e.to_str()).unwrap_or("") {
        "html" => "text/html; charset=utf-8",
        "css" => "text/css; charset=utf-8",
        "js" => "text/javascript; charset=utf-8",
        "svg" => "image/svg+xml",
        "png" => "image/png",
        _ => "application/octet-stream",
    }
}

/// Builds a response header from two plain strings.
fn header(name: &str, value: &str) -> Header {
    Header::from_bytes(name.as_bytes(), value.as_bytes()).expect("valid header")
}

/// Serves files and answers `/api` calls until the process is stopped.
fn main() {
    let args: Vec<String> = std::env::args().collect();
    let port: u16 = args.get(1).and_then(|p| p.parse().ok()).unwrap_or(4777);
    let ui = PathBuf::from(args.get(2).cloned().unwrap_or_else(|| "ui".into()));
    let ctx = Ctx { data_dir: PathBuf::from(args.get(3).cloned().unwrap_or_else(|| "TuringCheckData".into())) };
    let server = Server::http(("127.0.0.1", port)).expect("port available");
    println!("TuringCheck test server on http://127.0.0.1:{port}");
    for mut request in server.incoming_requests() {
        let url = request.url().split('?').next().unwrap_or("/").to_string();
        if request.method() == &Method::Post && url == "/api" {
            // The custom header blocks calls coming from other web pages; the names checked block a foreign name
            // that was made to point at this computer (DNS rebinding).
            let value = |name: &'static str| request.headers().iter().find(|h| h.field.equiv(name)).map(|h| h.value.as_str().to_ascii_lowercase());
            let hosts = [format!("127.0.0.1:{port}"), format!("localhost:{port}")];
            let host_ok = value("Host").is_some_and(|h| hosts.contains(&h));
            let origin_ok = value("Origin").map_or(true, |o| hosts.iter().any(|h| o == format!("http://{h}")));
            let trusted = host_ok && origin_ok && value("X-TuringCheck").is_some();
            let mut body = String::new();
            let _ = request.as_reader().read_to_string(&mut body);
            let call: Value = serde_json::from_str(&body).unwrap_or(Value::Null);
            let out = if !trusted {
                json!({ "error": "forbidden|Missing header, or request not made to this local address" })
            } else {
                match dispatch(&ctx, call["cmd"].as_str().unwrap_or(""), &call["args"]) {
                    Ok(v) => json!({ "ok": v }),
                    Err(e) => json!({ "error": e }),
                }
            };
            let _ = request.respond(Response::from_string(out.to_string()).with_header(header("Content-Type", "application/json")));
            continue;
        }
        let rel = if url == "/" { "index.html" } else { url.trim_start_matches('/') };
        if rel == "flicker-test.js" {
            // The flicker test of the interface is only known by this server, never by the program.
            let _ = request.respond(Response::from_string(include_str!("../flicker-test.js")).with_header(header("Content-Type", "text/javascript")).with_header(header("Cache-Control", "no-store")));
            continue;
        }
        let safe = !rel.contains("..") && !rel.contains(':') && !rel.contains('\\');
        let path = ui.join(rel);
        match fs::read(&path) {
            Ok(bytes) if safe => {
                let response = Response::from_data(bytes)
                    .with_header(header("Content-Type", mime(&path)))
                    .with_header(header("Cache-Control", "no-store"));
                let _ = request.respond(response);
            }
            _ => {
                let _ = request.respond(Response::from_string("not found").with_status_code(404));
            }
        }
    }
}
