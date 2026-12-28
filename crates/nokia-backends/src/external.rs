//! Starts other people's emulators as their own programs (desktop only).
//!
//! They live in `emulators/` next to the app (the Windows build bundles them), or in the folder
//! named by `RETROPHONE_EMULATORS`.

use nokia_core::FirmwareEngine;
use std::collections::HashMap;
use std::env::consts::EXE_SUFFIX;
use std::io::{BufRead, BufReader, Write};
use std::net::{TcpListener, TcpStream};
use std::path::{Path, PathBuf};
use std::process::{Child, Command};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, MutexGuard, OnceLock, PoisonError};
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

/// What this app has started for an emulator.
enum Running {
    Program(Child),
    /// The DCT3 browser build, served on a local port until `stop` is set.
    Server {
        port: u16,
        stop: Arc<AtomicBool>,
    },
}

fn running() -> MutexGuard<'static, HashMap<FirmwareEngine, Running>> {
    static RUNNING: OnceLock<Mutex<HashMap<FirmwareEngine, Running>>> = OnceLock::new();
    RUNNING
        .get_or_init(Default::default)
        .lock()
        .unwrap_or_else(PoisonError::into_inner)
}

/// `None` when stopped, else what is running, such as `http://127.0.0.1:5123`.
pub fn status(engine: FirmwareEngine) -> Option<String> {
    let mut all = running();
    let detail = match all.get_mut(&engine)? {
        Running::Program(child) => match child.try_wait() {
            Ok(None) => Some(format!("process {}", child.id())),
            _ => None,
        },
        Running::Server { port, .. } => Some(format!("http://127.0.0.1:{port}")),
    };
    if detail.is_none() {
        all.remove(&engine);
    }
    detail
}

/// Stops what this app started for `engine`. Browser tabs stay open but stop working.
pub fn stop(engine: FirmwareEngine) {
    match running().remove(&engine) {
        Some(Running::Program(mut child)) => {
            let _ = child.kill();
            let _ = child.wait();
        }
        Some(Running::Server { port, stop }) => {
            stop.store(true, Ordering::Relaxed);
            // Wakes the accept loop so it sees the flag.
            let _ = TcpStream::connect(("127.0.0.1", port));
        }
        None => {}
    }
}

/// Starts `engine`, or shows it again if it is running. The Series 40 emulator needs the phone's
/// `.mcusw` file; the others ask for firmware in their own windows.
pub fn start(engine: FirmwareEngine, firmware: Option<&Path>) -> Result<(), String> {
    let dir = folder();
    if engine == FirmwareEngine::Dct3 {
        let serving = match running().get(&engine) {
            Some(Running::Server { port, .. }) => Some(*port),
            _ => None,
        };
        let port = match serving {
            Some(port) => port,
            None => serve(dir.join("dct3-web"))?,
        };
        return open(&format!("http://127.0.0.1:{port}/index.html"));
    }
    let command = match engine {
        // shortcut: a second click while ngfxe runs does nothing; its window is already open.
        FirmwareEngine::Ngfxe if status(engine).is_some() => return Ok(()),
        FirmwareEngine::Ngfxe => {
            let mut command = Command::new(program(&dir, "ngfxe/ngfxe-desktop")?);
            command.arg("--data").arg(data_folder("ngfxe")?);
            command
        }
        FirmwareEngine::Series40 => {
            let firmware = firmware.ok_or("Choose the phone's .mcusw firmware file.")?;
            stop(engine);
            let mut command = Command::new(program(&dir, "c3emu/c3emu")?);
            command
                .arg(firmware)
                .arg("--storage")
                .arg(data_folder("c3emu")?);
            command
        }
        other => return Err(format!("{} cannot be started here yet.", other.name())),
    };
    let child = spawn(command)?;
    running().insert(engine, Running::Program(child));
    Ok(())
}

/// A data folder in the user's profile. ngfxe refuses to keep firmware inside a git work tree,
/// which `emulators/` is when the app runs from a checkout.
fn data_folder(name: &str) -> Result<PathBuf, String> {
    let home = std::env::var_os("USERPROFILE")
        .or_else(|| std::env::var_os("HOME"))
        .ok_or("No home folder for the emulator's data.")?;
    let dir = PathBuf::from(home).join("RetroPhone").join(name);
    fs::create_dir_all(&dir).map_err(|e| format!("{}: {e}", dir.display()))?;
    Ok(dir)
}

fn program(dir: &Path, name: &str) -> Result<PathBuf, String> {
    let path = dir.join(format!("{name}{EXE_SUFFIX}"));
    if path.is_file() {
        Ok(path)
    } else {
        Err(format!("{} is missing.", path.display()))
    }
}

fn spawn(mut command: Command) -> Result<Child, String> {
    command
        .spawn()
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
    spawn(command).map(drop)
}

/// Serves `root` on a free local port; the DCT3 emulator is a browser app.
fn serve(root: PathBuf) -> Result<u16, String> {
    if !root.join("index.html").is_file() {
        return Err(format!("{} is missing.", root.display()));
    }
    let listener = TcpListener::bind("127.0.0.1:0").map_err(|e| e.to_string())?;
    let port = listener.local_addr().map_err(|e| e.to_string())?.port();
    let stop = Arc::new(AtomicBool::new(false));
    let flag = stop.clone();
    thread::spawn(move || {
        for stream in listener.incoming().flatten() {
            if flag.load(Ordering::Relaxed) {
                break;
            }
            let root = root.clone();
            thread::spawn(move || drop(reply(&root, stream)));
        }
    });
    running().insert(FirmwareEngine::Dct3, Running::Server { port, stop });
    Ok(port)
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

    #[test]
    fn server_serves_reports_and_stops() {
        use std::io::Read;
        let dir = std::env::temp_dir().join(format!("rp-serve-{}", std::process::id()));
        fs::create_dir_all(&dir).unwrap();
        fs::write(dir.join("index.html"), "hello").unwrap();
        let port = serve(dir.clone()).unwrap();
        assert!(
            status(FirmwareEngine::Dct3)
                .unwrap()
                .ends_with(&port.to_string())
        );
        let mut stream = TcpStream::connect(("127.0.0.1", port)).unwrap();
        stream
            .write_all(b"GET / HTTP/1.1\r\nHost: x\r\n\r\n")
            .unwrap();
        let mut answer = String::new();
        stream.read_to_string(&mut answer).unwrap();
        assert!(
            answer.starts_with("HTTP/1.1 200") && answer.ends_with("hello"),
            "{answer}"
        );
        stop(FirmwareEngine::Dct3);
        assert_eq!(status(FirmwareEngine::Dct3), None);
        fs::remove_dir_all(&dir).unwrap();
    }
}
