//! A small file server for this machine only.

use std::{
    fs,
    io::{self, BufRead, BufReader, Write},
    net::{TcpListener, TcpStream},
    path::{Path, PathBuf},
    thread,
};

/// The security headers of the page; the community server sends the same.
const HEADERS: &str = include_str!("../../../web/headers.txt");

pub fn serve(dir: &Path, port: u16) -> Result<(), String> {
    let listen = |address: &str| TcpListener::bind((address, port));
    let v4 = listen("127.0.0.1").map_err(|e| format!("cannot listen on port {port}: {e}"))?;
    // `localhost` may mean either: take IPv6 too where there is one.
    if let Ok(v6) = listen("::1") {
        let dir = dir.to_path_buf();
        thread::spawn(move || accept(v6, dir));
    }
    println!("Serving on http://localhost:{port} (Ctrl+C stops)");
    accept(v4, dir.to_path_buf());
    Ok(())
}

fn accept(listener: TcpListener, dir: PathBuf) {
    for stream in listener.incoming().flatten() {
        let dir = dir.clone();
        // A browser that goes away mid-answer is not an error worth telling.
        thread::spawn(move || answer(stream, &dir));
    }
}

fn answer(mut stream: TcpStream, dir: &Path) -> io::Result<()> {
    let mut lines = BufReader::new(stream.try_clone()?).lines();
    let request = lines.next().transpose()?.unwrap_or_default();
    let mut gzip = false;
    for line in lines {
        let line = line?.to_ascii_lowercase();
        if line.is_empty() {
            break;
        }
        gzip |= line.starts_with("accept-encoding:") && line.contains("gzip");
    }
    let mut words = request.split(' ');
    let (method, url) = (words.next().unwrap_or(""), words.next().unwrap_or(""));
    if !matches!(method, "GET" | "HEAD") {
        return head(
            &mut stream,
            "405 Method Not Allowed",
            "Content-Length: 0\r\n",
        );
    }
    // There is no community server here, and the page asks: "nothing" rather than an error.
    if url == "/v1/info" {
        return head(&mut stream, "204 No Content", "");
    }
    let found = file_for(url).and_then(|name| {
        let path = dir.join(&name);
        let packed = dir.join(format!("{name}.gz"));
        match fs::read(packed) {
            Ok(data) if gzip => Some((name, data, true)),
            _ => fs::read(path).ok().map(|data| (name, data, false)),
        }
    });
    let Some((name, data, packed)) = found else {
        return head(&mut stream, "404 Not Found", "Content-Length: 0\r\n");
    };
    // Every other name holds a hash of its content; the page itself is asked for again.
    let cache = if name == "index.html" {
        "no-cache"
    } else {
        "public, max-age=31536000, immutable"
    };
    let encoding = if packed {
        "Content-Encoding: gzip\r\nVary: Accept-Encoding\r\n"
    } else {
        ""
    };
    head(
        &mut stream,
        "200 OK",
        &format!(
            "Content-Type: {}\r\nContent-Length: {}\r\nCache-Control: {cache}\r\n{encoding}",
            content_type(&name),
            data.len()
        ),
    )?;
    if method == "GET" {
        stream.write_all(&data)?;
    }
    Ok(())
}

fn head(stream: &mut TcpStream, status: &str, headers: &str) -> io::Result<()> {
    let security: String = HEADERS.lines().map(|line| format!("{line}\r\n")).collect();
    write!(
        stream,
        "HTTP/1.1 {status}\r\n{headers}{security}Connection: close\r\n\r\n"
    )
}

/// The file a URL asks for, relative to the served folder; nothing outside it.
fn file_for(url: &str) -> Option<String> {
    let path = url.split(['?', '#']).next()?.strip_prefix('/')?;
    if path.is_empty() {
        return Some("index.html".to_string());
    }
    // The build's names need no escapes, so none are read.
    let plain = path.split('/').all(|part| {
        !part.is_empty()
            && !part.starts_with('.')
            && part
                .bytes()
                .all(|b| b.is_ascii_alphanumeric() || b"-_.".contains(&b))
    });
    (plain && !path.ends_with(".gz")).then(|| path.to_string())
}

fn content_type(name: &str) -> &'static str {
    match name.rsplit('.').next().unwrap_or("") {
        "html" => "text/html; charset=utf-8",
        "js" => "text/javascript; charset=utf-8",
        "css" => "text/css; charset=utf-8",
        "wasm" => "application/wasm",
        "ico" => "image/x-icon",
        "ron" => "text/plain; charset=utf-8",
        _ => "application/octet-stream",
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_files_inside_the_folder_are_named() {
        assert_eq!(file_for("/").as_deref(), Some("index.html"));
        assert_eq!(file_for("/?v=1").as_deref(), Some("index.html"));
        assert_eq!(
            file_for("/app-1/snippets/p-2/src/web/idb.js").as_deref(),
            Some("app-1/snippets/p-2/src/web/idb.js")
        );
        for bad in [
            "/../x",
            "/a/../../x",
            "//etc/passwd",
            "/a\\b",
            "/.git",
            "/a.gz",
            "x",
            "/%2e%2e",
        ] {
            assert_eq!(file_for(bad), None, "{bad}");
        }
    }
}
