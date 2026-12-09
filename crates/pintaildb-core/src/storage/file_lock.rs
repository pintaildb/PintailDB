//! The lock a database file is held with while it is open: `FileSystem::OpenFile` with `FileLockType::WRITE_LOCK`
//! (or `READ_LOCK` read-only) in cpp-baseline/src/common/local_file_system.cpp @ rust-port-baseline.
//!
//! Another process can't open the file for writing while it is open here, nor at all while it is open here for
//! writing: two writers would each write blocks the other thinks are free, and the file would be corrupt. C++ takes a
//! POSIX record lock, which belongs to the process, so the same file opened twice in one process doesn't conflict.
//! Here the lock is an advisory whole-file lock ([`File::try_lock`]), which belongs to the open file instead; a
//! process keeps one per file and every open of that file in the process shares it, which gives the same result.
//!
//! On Windows a lock is mandatory: a lock on the file's bytes would stop this process's own reads and writes through
//! its other handles. There the lock covers one byte far past the end of any database file instead, as SQLite does,
//! so it excludes other processes' locks without being in the way of I/O.

use pintaildb_common::{Error, ErrorKind, Result};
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
    match try_lock(&file, read_only) {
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

/// [`File::try_lock_shared`] when `shared`, else [`File::try_lock`].
#[cfg(not(windows))]
fn try_lock(file: &File, shared: bool) -> std::result::Result<(), std::fs::TryLockError> {
    if shared {
        file.try_lock_shared()
    } else {
        file.try_lock()
    }
}

/// The byte the lock covers on Windows: past the end of any file, so locking it doesn't block reads or writes.
#[cfg(windows)]
const LOCK_OFFSET: u64 = 1 << 62;

/// `LockFileEx` on the one byte at [`LOCK_OFFSET`], without waiting: shared when `shared`, else exclusive.
#[cfg(windows)]
fn try_lock(file: &File, shared: bool) -> std::result::Result<(), std::fs::TryLockError> {
    use std::os::windows::io::AsRawHandle;
    use windows_sys::Win32::Foundation::ERROR_LOCK_VIOLATION;
    use windows_sys::Win32::Storage::FileSystem::{LOCKFILE_EXCLUSIVE_LOCK, LOCKFILE_FAIL_IMMEDIATELY, LockFileEx};
    use windows_sys::Win32::System::IO::OVERLAPPED;

    let mut flags = LOCKFILE_FAIL_IMMEDIATELY;
    if !shared {
        flags |= LOCKFILE_EXCLUSIVE_LOCK;
    }
    // SAFETY: OVERLAPPED is plain data (integers, a pointer union and an event handle), for which all zeroes is the
    // valid "no event" value.
    let mut overlapped: OVERLAPPED = unsafe { std::mem::zeroed() };
    overlapped.Anonymous.Anonymous.Offset = LOCK_OFFSET as u32;
    overlapped.Anonymous.Anonymous.OffsetHigh = (LOCK_OFFSET >> 32) as u32;
    // SAFETY: the handle is `file`'s, open for the whole call; `overlapped` lives on this stack frame for the whole
    // call, and the file isn't opened for overlapped I/O, so LockFileEx completes before returning and keeps no
    // pointer to it.
    let ok = unsafe { LockFileEx(file.as_raw_handle(), flags, 0, 1, 0, &mut overlapped) };
    if ok != 0 {
        return Ok(());
    }
    let error = std::io::Error::last_os_error();
    if error.raw_os_error() == Some(ERROR_LOCK_VIOLATION as i32) {
        Err(std::fs::TryLockError::WouldBlock)
    } else {
        Err(std::fs::TryLockError::Error(error))
    }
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
