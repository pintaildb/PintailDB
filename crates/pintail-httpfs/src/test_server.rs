//! A small HTTP/1.1 server for tests (feature `test-server`): it serves files from memory on 127.0.0.1, with HEAD,
//! GET and `Range: bytes=a-b`, keeps connections open, and can act as the servers the file system must cope with:
//! one that refuses HEAD, one that ignores ranges, one that fails for a while. It counts what it was asked.

use std::collections::HashMap;
use std::io::{BufRead, BufReader, Write};
use std::net::{TcpListener, TcpStream};
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};

/// What the server does, and what it was asked.
#[derive(Debug, Default)]
pub struct Behaviour {
    /// HEAD is answered with 405
    pub refuse_head: AtomicBool,
    /// a GET with a range gets the whole file, as 200
    pub ignore_ranges: AtomicBool,
    /// the next this many requests get 503
    pub fail_next: AtomicUsize,
    /// requests by method
    pub heads: AtomicUsize,
    pub gets: AtomicUsize,
    /// the bytes sent in bodies
    pub body_bytes: AtomicUsize,
}

/// A running server; it stops with the process.
#[derive(Debug, Clone)]
pub struct TestServer {
    pub port: u16,
    pub files: Arc<Mutex<HashMap<String, Vec<u8>>>>,
    pub behaviour: Arc<Behaviour>,
}

impl TestServer {
    pub fn start() -> Self {
        let listener = TcpListener::bind("127.0.0.1:0").expect("a port");
        let port = listener.local_addr().unwrap().port();
        let server = Self {
            port,
            files: Arc::default(),
            behaviour: Arc::default(),
        };
        let shared = server.clone();
        std::thread::spawn(move || {
            for stream in listener.incoming().flatten() {
                let shared = shared.clone();
                std::thread::spawn(move || shared.serve(stream));
            }
        });
        server
    }

    /// The URL of `name` (`/name`).
    pub fn url(&self, name: &str) -> String {
        format!("http://127.0.0.1:{}/{name}", self.port)
    }

    pub fn put(&self, name: &str, data: Vec<u8>) {
        self.files.lock().unwrap().insert(format!("/{name}"), data);
    }

    fn serve(&self, stream: TcpStream) {
        let mut reader = BufReader::new(stream.try_clone().unwrap());
        let mut stream = stream;
        loop {
            let mut line = String::new();
            if reader.read_line(&mut line).unwrap_or(0) == 0 {
                return;
            }
            let mut parts = line.split_whitespace();
            let (Some(method), Some(path)) = (parts.next().map(str::to_string), parts.next().map(str::to_string))
            else {
                return;
            };
            let mut range = None;
            loop {
                let mut header = String::new();
                if reader.read_line(&mut header).unwrap_or(0) == 0 {
                    return;
                }
                let header = header.trim_end();
                if header.is_empty() {
                    break;
                }
                if let Some((name, value)) = header.split_once(':')
                    && name.eq_ignore_ascii_case("range")
                {
                    range = value.trim().strip_prefix("bytes=").and_then(|r| {
                        let (a, b) = r.split_once('-')?;
                        Some((a.parse::<usize>().ok()?, b.parse::<usize>().ok()?))
                    });
                }
            }
            let head = method == "HEAD";
            if head {
                self.behaviour.heads.fetch_add(1, Ordering::SeqCst);
            } else {
                self.behaviour.gets.fetch_add(1, Ordering::SeqCst);
            }
            let response = self.answer(head, &path, range);
            if stream.write_all(&response).is_err() {
                return;
            }
        }
    }

    fn answer(&self, head: bool, path: &str, range: Option<(usize, usize)>) -> Vec<u8> {
        let b = &self.behaviour;
        let status_only = |status: &str| format!("HTTP/1.1 {status}\r\nContent-Length: 0\r\n\r\n").into_bytes();
        if b.fail_next
            .fetch_update(Ordering::SeqCst, Ordering::SeqCst, |n| n.checked_sub(1))
            .is_ok()
        {
            return status_only("503 Service Unavailable");
        }
        if head && b.refuse_head.load(Ordering::SeqCst) {
            return status_only("405 Method Not Allowed");
        }
        let files = self.files.lock().unwrap();
        let Some(data) = files.get(path) else {
            return status_only("404 Not Found");
        };
        let common = "ETag: \"v1\"\r\nLast-Modified: Wed, 21 Oct 2015 07:28:00 GMT\r\nAccept-Ranges: bytes\r\n";
        let (status, body, extra) = match range {
            Some((start, end)) if !b.ignore_ranges.load(Ordering::SeqCst) && start < data.len() => {
                let end = end.min(data.len() - 1);
                (
                    "206 Partial Content",
                    &data[start..=end],
                    format!("Content-Range: bytes {start}-{end}/{}\r\n", data.len()),
                )
            }
            Some(_) if !b.ignore_ranges.load(Ordering::SeqCst) => {
                return status_only("416 Range Not Satisfiable");
            }
            _ => ("200 OK", &data[..], String::new()),
        };
        let mut response = format!(
            "HTTP/1.1 {status}\r\n{common}{extra}Content-Length: {}\r\n\r\n",
            body.len()
        )
        .into_bytes();
        if !head {
            b.body_bytes.fetch_add(body.len(), Ordering::SeqCst);
            response.extend_from_slice(body);
        }
        response
    }
}
