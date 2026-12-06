//! What the page keeps between visits that isn't a notebook file: the History of queries run, and the cells of the
//! Untitled notebook. They are kept in the user's data folder, not in the browser, which keeps what a page stores per
//! origin: a notebook on another port, or started again on a free one, would see none of it.
//!
//! The folder is `PINTAIL_NOTEBOOK_DATA` when it is set, else `pintail/notebook` in the platform's data folder
//! (`~/Library/Application Support` on macOS, `$XDG_DATA_HOME` or `~/.local/share` elsewhere on Unix, `%APPDATA%`
//! on Windows). Two notebooks running at once share it: each write replaces a whole file, so a reader never sees half
//! of one, and the last write wins.

use std::path::{Path, PathBuf};
use std::sync::Mutex;
use std::sync::atomic::{AtomicU64, Ordering};

use serde_json::Value;

/// The most queries kept, newest first.
pub const MAX_HISTORY: usize = 200;
/// The longest query kept; a longer one would crowd out the rest.
pub const MAX_SQL: usize = 20_000;
/// About how much the history may take, in characters of SQL.
const MAX_TOTAL: usize = 1_000_000;

const HISTORY: &str = "history.json";
const UNTITLED: &str = "untitled.json";

/// The data folder of this user, as the module comment says; `None` when there is no home to put it in.
pub fn default_dir() -> Option<PathBuf> {
    if let Some(dir) = std::env::var_os("PINTAIL_NOTEBOOK_DATA").filter(|d| !d.is_empty()) {
        return Some(PathBuf::from(dir));
    }
    let base = if cfg!(windows) {
        std::env::var_os("APPDATA").map(PathBuf::from)
    } else if cfg!(target_os = "macos") {
        std::env::var_os("HOME").map(|h| PathBuf::from(h).join("Library/Application Support"))
    } else {
        std::env::var_os("XDG_DATA_HOME")
            .filter(|d| !d.is_empty())
            .map(PathBuf::from)
            .or_else(|| std::env::var_os("HOME").map(|h| PathBuf::from(h).join(".local/share")))
    };
    base.map(|b| b.join("pintail").join("notebook"))
}

/// The History and the Untitled notebook, in one folder.
pub struct Store {
    dir: PathBuf,
    /// one change at a time within this process (reading the history, changing it, writing it back)
    lock: Mutex<()>,
}

static NEXT_TEMPORARY: AtomicU64 = AtomicU64::new(0);

impl Store {
    /// Keeps them in `dir`, made when first written to.
    pub fn new(dir: impl Into<PathBuf>) -> Self {
        Store {
            dir: dir.into(),
            lock: Mutex::new(()),
        }
    }

    pub fn dir(&self) -> &Path {
        &self.dir
    }

    /// The queries run, newest first; an empty list when none are kept, or the file can't be read.
    pub fn history(&self) -> Vec<Value> {
        let _held = self.lock.lock().unwrap_or_else(|e| e.into_inner());
        self.read_history()
    }

    /// Puts `entry` first, in place of an older run of the same SQL; answers the list now kept.
    pub fn remember(&self, entry: Value) -> std::io::Result<Vec<Value>> {
        let _held = self.lock.lock().unwrap_or_else(|e| e.into_inner());
        let Some(sql) = sql_of(&entry) else {
            return Ok(self.read_history());
        };
        let mut list = self.read_history();
        list.retain(|e| sql_of(e) != Some(sql));
        list.insert(0, entry);
        self.write_history(list)
    }

    /// Keeps `list` as the history (after a query is taken out, or the list cleared, or moved here from a browser);
    /// answers the list now kept.
    pub fn replace_history(&self, list: Vec<Value>) -> std::io::Result<Vec<Value>> {
        let _held = self.lock.lock().unwrap_or_else(|e| e.into_inner());
        self.write_history(list)
    }

    fn read_history(&self) -> Vec<Value> {
        match std::fs::read(self.dir.join(HISTORY)) {
            Ok(bytes) => match serde_json::from_slice::<Value>(&bytes) {
                Ok(Value::Array(list)) => list.into_iter().filter(|e| sql_of(e).is_some()).collect(),
                _ => Vec::new(),
            },
            Err(_) => Vec::new(),
        }
    }

    /// Keeps the entries that are queries, short enough, once each, at most [`MAX_HISTORY`] of them.
    fn write_history(&self, list: Vec<Value>) -> std::io::Result<Vec<Value>> {
        let mut seen = std::collections::HashSet::new();
        let mut total = 0;
        let kept: Vec<Value> = list
            .into_iter()
            .filter(|e| sql_of(e).is_some_and(|sql| sql.len() <= MAX_SQL && seen.insert(sql.to_string())))
            .take(MAX_HISTORY)
            .take_while(|e| {
                total += sql_of(e).map_or(0, str::len) + 80;
                total <= MAX_TOTAL
            })
            .collect();
        self.write(HISTORY, &serde_json::to_vec(&kept).unwrap_or_default())?;
        Ok(kept)
    }

    /// The Untitled notebook as the page last kept it (`{"cells": [...], "at": ms}`); `None` when there is none.
    pub fn untitled(&self) -> Option<Value> {
        let bytes = std::fs::read(self.dir.join(UNTITLED)).ok()?;
        serde_json::from_slice::<Value>(&bytes)
            .ok()
            .filter(|v| v.get("cells").is_some_and(Value::is_array))
    }

    /// Keeps the Untitled notebook; `None` forgets it (it was saved to a file).
    pub fn keep_untitled(&self, untitled: Option<&Value>) -> std::io::Result<()> {
        let _held = self.lock.lock().unwrap_or_else(|e| e.into_inner());
        match untitled {
            Some(value) => self.write(UNTITLED, &serde_json::to_vec(value).unwrap_or_default()),
            None => match std::fs::remove_file(self.dir.join(UNTITLED)) {
                Err(e) if e.kind() != std::io::ErrorKind::NotFound => Err(e),
                _ => Ok(()),
            },
        }
    }

    /// Writes `bytes` beside `name` and moves them there, so a reader never sees half of them. The folder and the
    /// files are the user's alone: queries may hold what others shouldn't read.
    fn write(&self, name: &str, bytes: &[u8]) -> std::io::Result<()> {
        make_private_dir(&self.dir)?;
        let file = self.dir.join(name);
        let temporary = self.dir.join(format!(
            ".{name}.{}.{}.tmp",
            std::process::id(),
            NEXT_TEMPORARY.fetch_add(1, Ordering::Relaxed)
        ));
        write_private(&temporary, bytes)?;
        if let Err(e) = std::fs::rename(&temporary, &file) {
            let _ = std::fs::remove_file(&temporary);
            return Err(e);
        }
        Ok(())
    }
}

/// The SQL of a history entry: an object with `sql` (text) and `at` (a number).
fn sql_of(entry: &Value) -> Option<&str> {
    entry.get("at").filter(|a| a.is_number())?;
    entry.get("sql")?.as_str()
}

#[cfg(unix)]
fn make_private_dir(dir: &Path) -> std::io::Result<()> {
    use std::os::unix::fs::DirBuilderExt;
    std::fs::DirBuilder::new().recursive(true).mode(0o700).create(dir)
}

#[cfg(not(unix))]
fn make_private_dir(dir: &Path) -> std::io::Result<()> {
    std::fs::create_dir_all(dir)
}

#[cfg(unix)]
fn write_private(file: &Path, bytes: &[u8]) -> std::io::Result<()> {
    use std::io::Write;
    use std::os::unix::fs::OpenOptionsExt;
    let mut out = std::fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .mode(0o600)
        .open(file)?;
    out.write_all(bytes)
}

#[cfg(not(unix))]
fn write_private(file: &Path, bytes: &[u8]) -> std::io::Result<()> {
    std::fs::write(file, bytes)
}
