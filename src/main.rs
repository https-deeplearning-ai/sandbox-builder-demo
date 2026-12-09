use std::env;
use std::io::{self, BufRead, BufReader, Write};
use std::net::{TcpListener, TcpStream};
use std::thread;
use std::time::Duration;

const DEFAULT_PORT: u16 = 8888;
const READ_TIMEOUT: Duration = Duration::from_secs(5);

struct Asset {
    name: &'static str,
    content_type: &'static str,
    body: &'static [u8],
}

const INDEX: Asset = Asset {
    name: "index.html",
    content_type: "text/html; charset=utf-8",
    body: include_bytes!("../static/index.html"),
};

const HEALTH: Asset = Asset {
    name: "api",
    content_type: "application/json",
    body: br#"{"status":"ok","message":"Hello, world!"}"#,
};

const SVG: &str = "image/svg+xml";

const MEMES: &[Asset] = &[
    Asset { name: "borrow-checker.svg", content_type: SVG, body: include_bytes!("../static/memes/borrow-checker.svg") },
    Asset { name: "release-build.svg", content_type: SVG, body: include_bytes!("../static/memes/release-build.svg") },
    Asset { name: "unwrap-in-prod.svg", content_type: SVG, body: include_bytes!("../static/memes/unwrap-in-prod.svg") },
    Asset { name: "target-dir.svg", content_type: SVG, body: include_bytes!("../static/memes/target-dir.svg") },
];

/// The lab proxy may serve the app under a path prefix, so a request is
/// routed by its last path segment and never by its full path.
fn route(path: &str) -> Option<&'static Asset> {
    let last = path.trim_end_matches('/').rsplit('/').next().unwrap_or("");
    if last == HEALTH.name || path.contains("/api/") {
        return Some(&HEALTH);
    }
    if last.contains('.') && last != INDEX.name {
        return MEMES.iter().find(|asset| asset.name == last);
    }
    Some(&INDEX)
}

fn respond(stream: &mut TcpStream, status: &str, asset: Option<&Asset>, head_only: bool) -> io::Result<()> {
    let (content_type, body) = match asset {
        Some(asset) => (asset.content_type, asset.body),
        None => ("text/plain; charset=utf-8", status.as_bytes()),
    };
    write!(
        stream,
        "HTTP/1.1 {status}\r\nContent-Type: {content_type}\r\nContent-Length: {}\r\nCache-Control: no-cache\r\nConnection: close\r\n\r\n",
        body.len()
    )?;
    if !head_only {
        stream.write_all(body)?;
    }
    stream.flush()
}

fn handle(mut stream: TcpStream) -> io::Result<()> {
    stream.set_read_timeout(Some(READ_TIMEOUT))?;
    let mut reader = BufReader::new(stream.try_clone()?);
    let mut request_line = String::new();
    reader.read_line(&mut request_line)?;
    let mut header = String::new();
    while reader.read_line(&mut header)? > 2 {
        header.clear();
    }

    let mut parts = request_line.split_whitespace();
    let (method, target) = (parts.next().unwrap_or(""), parts.next().unwrap_or(""));
    // The query string can carry the lab's access token, so it never reaches the log.
    let path = target.split(['?', '#']).next().unwrap_or("");
    let asset = match method {
        "GET" | "HEAD" => route(path),
        _ => {
            println!("{method} {path} -> 405");
            return respond(&mut stream, "405 Method Not Allowed", None, false);
        }
    };
    let status = if asset.is_some() { "200 OK" } else { "404 Not Found" };
    println!("{method} {path} -> {}", &status[..3]);
    respond(&mut stream, status, asset, method == "HEAD")
}

fn main() -> io::Result<()> {
    let port = match env::var("PORT") {
        Ok(value) => value
            .parse::<u16>()
            .map_err(|err| io::Error::new(io::ErrorKind::InvalidInput, format!("PORT={value}: {err}")))?,
        Err(_) => DEFAULT_PORT,
    };
    let listener = TcpListener::bind(("0.0.0.0", port))?;
    println!("Hello, world! Serving memes on port {port}");
    for stream in listener.incoming() {
        match stream {
            Ok(stream) => {
                thread::spawn(move || {
                    if let Err(err) = handle(stream) {
                        eprintln!("request failed: {err}");
                    }
                });
            }
            Err(err) => eprintln!("accept failed: {err}"),
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn name(target: &str) -> Option<&'static str> {
        route(target).map(|asset| asset.name)
    }

    #[test]
    fn serves_index_at_root_and_under_a_prefix() {
        assert_eq!(name("/"), Some("index.html"));
                assert_eq!(name("/lab/123/"), Some("index.html"));
        assert_eq!(name("/index.html"), Some("index.html"));
    }

    #[test]
    fn serves_health_on_api() {
        assert_eq!(name("/api"), Some("api"));
        assert_eq!(name("/lab/123/api"), Some("api"));
        assert_eq!(name("/api/status"), Some("api"));
    }

    #[test]
    fn serves_memes_by_file_name_under_any_prefix() {
        assert_eq!(name("/memes/borrow-checker.svg"), Some("borrow-checker.svg"));
        assert_eq!(name("/lab/123/memes/target-dir.svg"), Some("target-dir.svg"));
    }

    #[test]
    fn unknown_files_are_not_found() {
        assert_eq!(name("/favicon.ico"), None);
        assert_eq!(name("/memes/nope.svg"), None);
    }
}
