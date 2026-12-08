//! Single-instance support for `supreme -a PATH…`.
//!
//! The running editor listens on a random 127.0.0.1 port and writes
//! `<port> <token>` to a per-user file. A second process started with `-a`
//! reads that file, sends the token and its paths, and exits. Without a
//! live editor it falls back to opening a new window.

use std::collections::hash_map::RandomState;
use std::fs;
use std::hash::{BuildHasher, Hasher};
use std::io::{BufRead, BufReader, Write};
use std::net::{Ipv4Addr, SocketAddr, TcpListener, TcpStream};
use std::path::PathBuf;
use std::sync::mpsc::Sender;
use std::time::Duration;

const MAGIC: &str = "supreme-open-v1";
const TIMEOUT: Duration = Duration::from_millis(500);

fn port_file() -> PathBuf {
    let dir = std::env::var_os("XDG_RUNTIME_DIR")
        .map(PathBuf::from)
        .unwrap_or_else(std::env::temp_dir);
    let user = std::env::var("USER")
        .or_else(|_| std::env::var("USERNAME"))
        .unwrap_or_default();
    dir.join(format!("supreme-{user}.port"))
}

fn random_token() -> String {
    let mut h = RandomState::new().build_hasher();
    h.write_u128(
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap_or_default()
            .as_nanos(),
    );
    h.write_u32(std::process::id());
    let a = h.finish();
    h.write_u64(a);
    format!("{a:016x}{:016x}", h.finish())
}

/// Hands `paths` to a running editor. Returns false if none answered.
pub fn send(paths: &[PathBuf]) -> bool {
    try_send(paths).unwrap_or(false)
}

fn try_send(paths: &[PathBuf]) -> std::io::Result<bool> {
    let content = fs::read_to_string(port_file())?;
    let mut parts = content.split_whitespace();
    let (Some(port), Some(token)) = (parts.next(), parts.next()) else {
        return Ok(false);
    };
    let Ok(port) = port.parse::<u16>() else { return Ok(false) };

    let addr = SocketAddr::from((Ipv4Addr::LOCALHOST, port));
    let mut stream = TcpStream::connect_timeout(&addr, TIMEOUT)?;
    stream.set_read_timeout(Some(TIMEOUT))?;
    let mut msg = format!("{MAGIC} {token}\n");
    for p in paths {
        msg.push_str(&p.to_string_lossy());
        msg.push('\n');
    }
    msg.push('\n');
    stream.write_all(msg.as_bytes())?;

    let mut reply = String::new();
    BufReader::new(stream).read_line(&mut reply)?;
    Ok(reply.trim() == "ok")
}

/// Starts listening in a background thread. Each request delivers its
/// paths (possibly none, which means "just focus") on `tx`, then calls
/// `wake` so the UI picks them up.
pub fn listen(tx: Sender<Vec<PathBuf>>, wake: impl Fn() + Send + 'static) -> std::io::Result<()> {
    let listener = TcpListener::bind((Ipv4Addr::LOCALHOST, 0))?;
    let port = listener.local_addr()?.port();
    let token = random_token();
    write_private(&port_file(), &format!("{port} {token}\n"))?;

    std::thread::spawn(move || {
        for stream in listener.incoming().flatten() {
            if let Some(paths) = handle(stream, &token) {
                if tx.send(paths).is_err() {
                    break;
                }
                wake();
            }
        }
    });
    Ok(())
}

fn handle(stream: TcpStream, token: &str) -> Option<Vec<PathBuf>> {
    stream.set_read_timeout(Some(TIMEOUT)).ok()?;
    let mut reader = BufReader::new(stream.try_clone().ok()?);
    let mut header = String::new();
    reader.read_line(&mut header).ok()?;
    if header.trim_end() != format!("{MAGIC} {token}") {
        return None;
    }
    let mut paths = Vec::new();
    for line in reader.lines() {
        let line = line.ok()?;
        if line.is_empty() {
            break;
        }
        paths.push(PathBuf::from(line));
    }
    let _ = (&stream).write_all(b"ok\n");
    Some(paths)
}

fn write_private(path: &std::path::Path, content: &str) -> std::io::Result<()> {
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        let mut f = fs::OpenOptions::new()
            .write(true)
            .create(true)
            .truncate(true)
            .mode(0o600)
            .open(path)?;
        f.write_all(content.as_bytes())
    }
    #[cfg(not(unix))]
    {
        fs::write(path, content)
    }
}
