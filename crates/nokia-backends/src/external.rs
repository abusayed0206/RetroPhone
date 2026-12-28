//! Starts other people's emulators as their own programs (desktop only).
//!
//! They live in `emulators/` next to the app (the Windows build bundles them), or in the folder
//! named by `RETROPHONE_EMULATORS`.

use nokia_core::FirmwareEngine;
use std::env::consts::EXE_SUFFIX;
use std::io::{BufRead, BufReader, Write};
use std::net::{TcpListener, TcpStream};
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::OnceLock;
use std::{fs, thread};

pub fn folder() -> PathBuf {
    if let Some(dir) = std::env::var_os("RETROPHONE_EMULATORS") {
        return dir.into();
    }
    std::env::current_exe()
        .ok()
        .and_then(|exe| Some(exe.parent()?.join("emulators")))
        .unwrap_or_else(|| "emulators".into())
}

/// Starts `engine`. The Series 40 emulator needs the phone's `.mcusw` file; the others ask for
/// firmware in their own windows.
pub fn start(engine: FirmwareEngine, firmware: Option<&Path>) -> Result<(), String> {
    let dir = folder();
    match engine {
        FirmwareEngine::Ngfxe => run(Command::new(program(&dir, "ngfxe/ngfxe-desktop")?)),
        FirmwareEngine::Series40 => {
            let firmware = firmware.ok_or("Choose the phone's .mcusw firmware file.")?;
            let mut command = Command::new(program(&dir, "c3emu/c3emu")?);
            command
                .arg(firmware)
                .arg("--storage")
                .arg(dir.join("c3emu-data"));
            run(command)
        }
        FirmwareEngine::Dct3 => {
            let port = serve(dir.join("dct3-web"))?;
            open(&format!("http://127.0.0.1:{port}/index.html"))
        }
        other => Err(format!("{} cannot be started here yet.", other.name())),
    }
}

fn program(dir: &Path, name: &str) -> Result<PathBuf, String> {
    let path = dir.join(format!("{name}{EXE_SUFFIX}"));
    if path.is_file() {
        Ok(path)
    } else {
        Err(format!("{} is missing.", path.display()))
    }
}

fn run(mut command: Command) -> Result<(), String> {
    command
        .spawn()
        .map(drop)
        .map_err(|e| format!("{}: {e}", command.get_program().to_string_lossy()))
}

fn open(url: &str) -> Result<(), String> {
    #[cfg(windows)]
    let command = {
        let mut c = Command::new("cmd");
        c.args(["/C", "start", "", url]);
        c
    };
    #[cfg(target_os = "macos")]
    let command = {
        let mut c = Command::new("open");
        c.arg(url);
        c
    };
    #[cfg(all(unix, not(target_os = "macos")))]
    let command = {
        let mut c = Command::new("xdg-open");
        c.arg(url);
        c
    };
    run(command)
}

/// Serves `root` on a local port, once per app run; the DCT3 emulator is a browser app.
fn serve(root: PathBuf) -> Result<u16, String> {
    static PORT: OnceLock<u16> = OnceLock::new();
    if let Some(port) = PORT.get() {
        return Ok(*port);
    }
    if !root.join("index.html").is_file() {
        return Err(format!("{} is missing.", root.display()));
    }
    let listener = TcpListener::bind("127.0.0.1:0").map_err(|e| e.to_string())?;
    let port = listener.local_addr().map_err(|e| e.to_string())?.port();
    thread::spawn(move || {
        for stream in listener.incoming().flatten() {
            let root = root.clone();
            thread::spawn(move || drop(reply(&root, stream)));
        }
    });
    Ok(*PORT.get_or_init(|| port))
}

fn reply(root: &Path, mut stream: TcpStream) -> std::io::Result<()> {
    let mut reader = BufReader::new(&stream);
    let mut first = String::new();
    reader.read_line(&mut first)?;
    // Read the rest of the request so closing the socket does not reset it.
    let mut line = String::new();
    while reader.read_line(&mut line)? > 2 {
        line.clear();
    }
    let file = first.split_whitespace().nth(1).and_then(file_for);
    let (status, body) = match file.as_deref().map(|f| fs::read(root.join(f))) {
        Some(Ok(body)) => ("200 OK", body),
        _ => ("404 Not Found", b"not found".to_vec()),
    };
    // Cross-origin isolation lets the emulator use its threaded DSP.
    write!(
        stream,
        "HTTP/1.1 {status}\r\nContent-Type: {}\r\nContent-Length: {}\r\n\
         Cross-Origin-Opener-Policy: same-origin\r\nCross-Origin-Embedder-Policy: require-corp\r\n\
         Connection: close\r\n\r\n",
        mime(file.as_deref().unwrap_or("")),
        body.len()
    )?;
    stream.write_all(&body)
}

/// The file a request path names, or `None` if it would leave the folder.
fn file_for(target: &str) -> Option<String> {
    let path = target.split(['?', '#']).next()?.trim_start_matches('/');
    let safe = !path
        .split('/')
        .any(|part| part == ".." || part.contains([':', '\\']));
    let path = if path.is_empty() || path.ends_with('/') {
        format!("{path}index.html")
    } else {
        path.to_owned()
    };
    safe.then_some(path)
}

fn mime(file: &str) -> &'static str {
    match file.rsplit('.').next().unwrap_or("") {
        "html" => "text/html; charset=utf-8",
        "js" | "mjs" => "text/javascript",
        "wasm" => "application/wasm",
        "css" => "text/css",
        "json" => "application/json",
        "png" => "image/png",
        "svg" => "image/svg+xml",
        "opus" | "ogg" => "audio/ogg",
        _ => "application/octet-stream",
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn serves_only_files_inside_the_folder() {
        assert_eq!(file_for("/").as_deref(), Some("index.html"));
        assert_eq!(file_for("/next/?x=1").as_deref(), Some("next/index.html"));
        assert_eq!(
            file_for("/shells/3310/body.png").as_deref(),
            Some("shells/3310/body.png")
        );
        assert_eq!(file_for("/../secret"), None);
        assert_eq!(file_for("/C:/Windows/win.ini"), None);
        assert_eq!(file_for("/a\\..\\b"), None);
        assert_eq!(mime("dct3.wasm"), "application/wasm");
    }
}
