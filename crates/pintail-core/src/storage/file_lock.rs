//! The lock a database file is held with while it is open: `FileSystem::OpenFile` with `FileLockType::WRITE_LOCK`
//! (or `READ_LOCK` read-only) in cpp-baseline/src/common/local_file_system.cpp @ rust-port-baseline.
//!
//! Another process can't open the file for writing while it is open here, nor at all while it is open here for
//! writing: two writers would each write blocks the other thinks are free, and the file would be corrupt. C++ takes a
//! POSIX record lock, which belongs to the process, so the same file opened twice in one process doesn't conflict.
//! Here the lock is an advisory whole-file lock ([`File::try_lock`]), which belongs to the open file instead; a
//! process keeps one per file and every open of that file in the process shares it, which gives the same result.

use pintail_common::{Error, ErrorKind, Result};
use std::collections::HashMap;
use std::fs::File;
use std::path::{Path, PathBuf};
use std::sync::{Arc, LazyLock, Mutex, Weak};

/// The lock this process holds on one database file; it is let go when the last open of the file ends.
#[derive(Debug)]
pub struct FileLock {
    /// the file opened to hold the lock with
    _file: File,
}

/// The files this process holds a lock on, by their canonical path.
static HELD: LazyLock<Mutex<HashMap<PathBuf, Weak<FileLock>>>> = LazyLock::new(|| Mutex::new(HashMap::new()));

/// Locks the database file at `path`: shared when `read_only`, else exclusive. Fails when another process holds a
/// lock that conflicts.
pub fn lock(path: &Path, read_only: bool) -> Result<Arc<FileLock>> {
    let key = std::fs::canonicalize(path).unwrap_or_else(|_| path.to_path_buf());
    let mut held = HELD.lock().unwrap_or_else(|p| p.into_inner());
    held.retain(|_, lock| lock.strong_count() > 0);
    if let Some(lock) = held.get(&key).and_then(Weak::upgrade) {
        return Ok(lock);
    }
    let file = File::open(path).map_err(|e| Error::new(ErrorKind::Io, format!("{}: {e}", path.display())))?;
    let locked = if read_only {
        file.try_lock_shared()
    } else {
        file.try_lock()
    };
    match locked {
        Ok(()) => {}
        Err(std::fs::TryLockError::WouldBlock) => {
            return Err(Error::new(
                ErrorKind::Io,
                format!(
                    "Could not set lock on file \"{}\": Conflicting lock is held by another process. See also \
                     https://duckdb.org/docs/stable/connect/concurrency",
                    path.display()
                ),
            ));
        }
        // a file system without locks (some network ones): open it as before rather than not at all
        Err(std::fs::TryLockError::Error(e)) if e.kind() == std::io::ErrorKind::Unsupported => {}
        Err(std::fs::TryLockError::Error(e)) => {
            return Err(Error::new(
                ErrorKind::Io,
                format!("Could not set lock on file \"{}\": {e}", path.display()),
            ));
        }
    }
    let lock = Arc::new(FileLock { _file: file });
    held.insert(key, Arc::downgrade(&lock));
    Ok(lock)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn opens_in_one_process_share_the_lock() {
        let path = std::env::temp_dir().join(format!("pintail-lock-{}.db", std::process::id()));
        std::fs::write(&path, b"x").unwrap();
        let first = lock(&path, false).unwrap();
        let second = lock(&path, false).unwrap();
        assert!(Arc::ptr_eq(&first, &second));
        // another open file of it, as another process would have, can't lock it while it is held
        let other = File::open(&path).unwrap();
        assert!(matches!(
            other.try_lock_shared(),
            Err(std::fs::TryLockError::WouldBlock)
        ));
        drop((first, second));
        other.try_lock().unwrap();
        drop(other);
        let _ = std::fs::remove_file(&path);
    }
}
