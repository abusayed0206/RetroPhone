//! Saved files: a folder on desktop, IndexedDB in the browser.
//!
//! Names are `<game id>.jar`, `.phone`, `.records`, `<game id>.<phone id>.state`,
//! plus one shared `soundfont.sf2`.

use crate::{Msg, Outbox};

pub const SOUND_FONT: &str = "soundfont.sf2";

/// Results and failures arrive as [`Msg`] values.
pub struct Store {
    outbox: Outbox,
    #[cfg(not(target_arch = "wasm32"))]
    dir: std::path::PathBuf,
}

fn is_library_file(name: &str) -> bool {
    name.ends_with(".jar") || name.ends_with(".phone")
}

#[cfg(not(target_arch = "wasm32"))]
impl Store {
    pub fn new(outbox: Outbox) -> Self {
        let dir = eframe::storage_dir("RetroPhone")
            .unwrap_or_else(|| "RetroPhone".into())
            .join("games");
        if let Err(error) = std::fs::create_dir_all(&dir) {
            outbox.error(format!("Cannot create {}: {error}", dir.display()));
        }
        Self { outbox, dir }
    }

    // shortcut: reads every game at start, add an index file when libraries reach thousands
    pub fn load_library(&self) {
        let (dir, outbox) = (self.dir.clone(), self.outbox.clone());
        std::thread::spawn(move || {
            let names = std::fs::read_dir(&dir).into_iter().flatten().flatten();
            let files = names
                .filter_map(|entry| entry.file_name().into_string().ok())
                .filter(|name| is_library_file(name))
                .filter_map(|name| Some((std::fs::read(dir.join(&name)).ok()?, name)))
                .map(|(bytes, name)| (name, bytes))
                .collect();
            outbox.send(Msg::Library(files));
        });
    }

    /// Reads several files, then sends `done` with one slot per name.
    pub fn fetch(
        &self,
        names: Vec<String>,
        done: impl FnOnce(Vec<Option<Vec<u8>>>) -> Msg + 'static,
    ) {
        let files = names
            .iter()
            .map(|name| std::fs::read(self.dir.join(name)).ok())
            .collect();
        self.outbox.send(done(files));
    }

    pub fn put(&self, name: &str, bytes: Vec<u8>) {
        // Rename after writing, so a crash cannot leave a half-written save.
        let temporary = self.dir.join(format!("{name}.tmp"));
        let result = std::fs::write(&temporary, bytes)
            .and_then(|()| std::fs::rename(&temporary, self.dir.join(name)));
        if let Err(error) = result {
            self.outbox.error(format!("Could not save: {error}"));
        }
    }

    pub fn delete(&self, name: &str) {
        match std::fs::remove_file(self.dir.join(name)) {
            Err(error) if error.kind() != std::io::ErrorKind::NotFound => {
                self.outbox
                    .error(format!("Could not remove a file: {error}"));
            }
            _ => {}
        }
    }
}

#[cfg(target_arch = "wasm32")]
mod idb {
    use wasm_bindgen::prelude::*;

    #[wasm_bindgen(inline_js = r#"
let db;
const open = () => db ??= new Promise((ok, no) => {
  const r = indexedDB.open("retrophone", 1);
  r.onupgradeneeded = () => r.result.createObjectStore("files");
  r.onsuccess = () => ok(r.result);
  r.onerror = () => no(r.error);
});
const run = async (mode, action) => {
  const d = await open();
  return new Promise((ok, no) => {
    const t = d.transaction("files", mode);
    const r = action(t.objectStore("files"));
    t.oncomplete = () => ok(r.result);
    t.onerror = t.onabort = () => no(t.error);
  });
};
export const idb_keys = () => run("readonly", s => s.getAllKeys());
export const idb_get = k => run("readonly", s => s.get(k));
export const idb_put = (k, v) => run("readwrite", s => s.put(v, k));
export const idb_delete = k => run("readwrite", s => s.delete(k));
"#)]
    extern "C" {
        #[wasm_bindgen(catch)]
        pub async fn idb_keys() -> Result<JsValue, JsValue>;
        #[wasm_bindgen(catch)]
        pub async fn idb_get(key: &str) -> Result<JsValue, JsValue>;
        #[wasm_bindgen(catch)]
        pub async fn idb_put(key: &str, value: js_sys::Uint8Array) -> Result<JsValue, JsValue>;
        #[wasm_bindgen(catch)]
        pub async fn idb_delete(key: &str) -> Result<JsValue, JsValue>;
    }

    pub async fn get(key: &str) -> Result<Option<Vec<u8>>, JsValue> {
        let value = idb_get(key).await?;
        Ok((!value.is_undefined()).then(|| js_sys::Uint8Array::new(&value).to_vec()))
    }
}

#[cfg(target_arch = "wasm32")]
impl Store {
    pub fn new(outbox: Outbox) -> Self {
        Self { outbox }
    }

    pub fn load_library(&self) {
        self.run("Could not open your saved games", async |outbox| {
            let mut files = Vec::new();
            for name in js_sys::Array::from(&idb::idb_keys().await?) {
                let Some(name) = name.as_string().filter(|name| is_library_file(name)) else {
                    continue;
                };
                if let Some(bytes) = idb::get(&name).await? {
                    files.push((name, bytes));
                }
            }
            outbox.send(Msg::Library(files));
            Ok(())
        });
    }

    pub fn fetch(
        &self,
        names: Vec<String>,
        done: impl FnOnce(Vec<Option<Vec<u8>>>) -> Msg + 'static,
    ) {
        self.run("Could not open the game", async move |outbox| {
            let mut files = Vec::new();
            for name in names {
                files.push(idb::get(&name).await?);
            }
            outbox.send(done(files));
            Ok(())
        });
    }

    pub fn put(&self, name: &str, bytes: Vec<u8>) {
        let name = name.to_owned();
        self.run("Could not save", async move |_| {
            idb::idb_put(&name, js_sys::Uint8Array::from(&bytes[..])).await?;
            Ok(())
        });
    }

    pub fn delete(&self, name: &str) {
        let name = name.to_owned();
        self.run("Could not remove a file", async move |_| {
            idb::idb_delete(&name).await?;
            Ok(())
        });
    }

    fn run(
        &self,
        what: &'static str,
        job: impl AsyncFnOnce(&Outbox) -> Result<(), wasm_bindgen::JsValue> + 'static,
    ) {
        let outbox = self.outbox.clone();
        wasm_bindgen_futures::spawn_local(async move {
            if let Err(error) = job(&outbox).await {
                outbox.error(format!("{what}: {error:?}"));
            }
        });
    }
}
