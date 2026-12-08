//! Local preview: serve the built site and rebuild it when the vault changes.

use std::fs;
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant, SystemTime};

use anyhow::{Result, anyhow};
use tiny_http::{Header, Response, Server};

use crate::site;
use dlt_core::analyze::analyze;
use dlt_core::config::Config;
use dlt_core::model::Severity;
use dlt_core::vault::Vault;

pub fn serve(config_path: &Path, out: &Path, host: &str, port: u16, module: Option<&[u8]>) -> Result<()> {
    let mut built_at = rebuild(config_path, out, module)?;
    let server = Server::http((host, port)).map_err(|e| anyhow!("cannot listen on {host}:{port}: {e}"))?;
    println!("Serving http://{host}:{port}/ (rebuilds when the vault changes; Ctrl-C to stop)");

    let mut last_check = Instant::now();
    for request in server.incoming_requests() {
        if last_check.elapsed() > Duration::from_millis(300) {
            last_check = Instant::now();
            let vault_dir = Config::load(config_path).map(|c| c.vault_dir()).unwrap_or_default();
            if newest(&vault_dir).max(modified(config_path)) > built_at {
                match rebuild(config_path, out, module) {
                    Ok(at) => built_at = at,
                    Err(e) => {
                        eprintln!("rebuild failed: {e:#}");
                        built_at = SystemTime::now();
                    }
                }
            }
        }
        let response = match resolve(out, request.url()) {
            Some(path) => match fs::read(&path) {
                Ok(bytes) => Response::from_data(bytes).with_header(content_type(&path)),
                Err(_) => not_found(out),
            },
            None => not_found(out),
        };
        let _ = request.respond(response);
    }
    Ok(())
}

fn rebuild(config_path: &Path, out: &Path, module: Option<&[u8]>) -> Result<SystemTime> {
    let started = SystemTime::now();
    let cfg = Config::load(config_path)?;
    let vault = Vault::load(&cfg.vault_dir(), &cfg.vault)?;
    let an = analyze(&cfg, &vault);
    for d in an.diagnostics.iter().filter(|d| d.severity == Severity::Error) {
        eprintln!("{d}");
    }
    site::build(&cfg, &vault, &an, out, module)?;
    println!(
        "built {} pages, {} errors, {} warnings",
        vault.notes.len(),
        an.errors(),
        an.warnings()
    );
    Ok(started)
}

fn modified(path: &Path) -> SystemTime {
    fs::metadata(path).and_then(|m| m.modified()).unwrap_or(SystemTime::UNIX_EPOCH)
}

/// Latest modification time of anything under `dir`.
fn newest(dir: &Path) -> SystemTime {
    let mut latest = modified(dir);
    if let Ok(entries) = fs::read_dir(dir) {
        for entry in entries.flatten() {
            let path = entry.path();
            if entry.file_name().to_string_lossy().starts_with('.') {
                continue;
            }
            latest = latest.max(if path.is_dir() { newest(&path) } else { modified(&path) });
        }
    }
    latest
}

/// Map a request path to a file inside `out`, refusing anything that would leave it.
fn resolve(out: &Path, url: &str) -> Option<PathBuf> {
    let path = url.split(['?', '#']).next().unwrap_or("");
    let decoded = percent_decode(path);
    let mut file = out.to_path_buf();
    for part in decoded.split('/').filter(|p| !p.is_empty()) {
        if part == ".." || part.contains('\\') {
            return None;
        }
        file.push(part);
    }
    if file.is_dir() {
        file.push("index.html");
    }
    file.is_file().then_some(file)
}

fn percent_decode(s: &str) -> String {
    let bytes = s.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b'%'
            && let Some(hex) = s.get(i + 1..i + 3)
            && let Ok(byte) = u8::from_str_radix(hex, 16)
        {
            out.push(byte);
            i += 3;
        } else {
            out.push(bytes[i]);
            i += 1;
        }
    }
    String::from_utf8_lossy(&out).into_owned()
}

fn content_type(path: &Path) -> Header {
    let mime = match path.extension().and_then(|e| e.to_str()).unwrap_or("") {
        "html" => "text/html; charset=utf-8",
        "css" => "text/css; charset=utf-8",
        "js" => "text/javascript; charset=utf-8",
        "json" => "application/json; charset=utf-8",
        "md" | "txt" => "text/plain; charset=utf-8",
        "svg" => "image/svg+xml",
        "png" => "image/png",
        "jpg" | "jpeg" => "image/jpeg",
        "gif" => "image/gif",
        "webp" => "image/webp",
        "woff2" => "font/woff2",
        "wasm" => "application/wasm",
        _ => "application/octet-stream",
    };
    Header::from_bytes("Content-Type", mime).expect("static header")
}

fn not_found(out: &Path) -> Response<std::io::Cursor<Vec<u8>>> {
    let body = fs::read(out.join("404.html")).unwrap_or_else(|_| b"Not found".to_vec());
    Response::from_data(body)
        .with_status_code(404)
        .with_header(content_type(Path::new("404.html")))
}
