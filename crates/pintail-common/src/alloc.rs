//! The allocator of the processes that run PintailDB (the shell declares it as its global allocator): the system's,
//! except that on macOS a block of [`MAPPED_FROM`] bytes or more is a mapping of its own, given back to the system
//! when it is freed.
//!
//! macOS's malloc keeps blocks of up to about a megabyte in its "small" regions, and a freed one stays in its region,
//! dirty, until its neighbours are freed too. A query frees many short-lived buffers of a few hundred kilobytes (a
//! scan's windows, a join build's growing columns, an aggregate's partitions) among blocks that live on (the storage
//! blocks it reads), so what it once used stays in its footprint: up to a third more than it holds at its peak.
//! glibc maps such blocks on Linux by default, which is what this does on macOS.

use std::alloc::{GlobalAlloc, Layout, System};

/// The bytes from which a block is a mapping of its own: below this, mappings would cost more in system calls than
/// they give back (a scan allocates buffers of 256 KiB per column as it goes).
pub const MAPPED_FROM: usize = 512 * 1024;

/// The global allocator of a PintailDB process; see the module.
#[derive(Debug, Default, Clone, Copy)]
pub struct PintailAllocator;

/// Whether a block of `size` bytes, of alignment `align`, is a mapping of its own.
#[inline]
fn mapped(size: usize, align: usize) -> bool {
    cfg!(all(target_os = "macos", not(miri))) && size >= MAPPED_FROM && align <= map::PAGE
}

#[cfg(all(target_os = "macos", not(miri)))]
mod map {
    /// The page size mappings are rounded to: that of Apple silicon, a multiple of Intel's.
    pub const PAGE: usize = 16 * 1024;

    pub fn length(size: usize) -> usize {
        size.div_ceil(PAGE) * PAGE
    }

    /// A new mapping of `size` bytes, zeroed, or null.
    pub fn map(size: usize) -> *mut u8 {
        // SAFETY: an anonymous private mapping at an address of the system's choosing touches no memory of ours;
        // the result is checked for failure.
        let p = unsafe {
            libc::mmap(
                std::ptr::null_mut(),
                length(size),
                libc::PROT_READ | libc::PROT_WRITE,
                libc::MAP_PRIVATE | libc::MAP_ANON,
                -1,
                0,
            )
        };
        if p == libc::MAP_FAILED {
            std::ptr::null_mut()
        } else {
            p.cast()
        }
    }

    /// Gives back the mapping of `size` bytes at `p`.
    ///
    /// # Safety
    /// `p` is a mapping of `size` bytes from [`map`], not given back yet, and nothing uses it after this.
    pub unsafe fn unmap(p: *mut u8, size: usize) {
        // SAFETY: by the caller, `p` and the rounded length are those of one live mapping of `map`.
        unsafe { libc::munmap(p.cast(), length(size)) };
    }
}

#[cfg(not(all(target_os = "macos", not(miri))))]
mod map {
    pub const PAGE: usize = 0;

    pub fn map(_size: usize) -> *mut u8 {
        unreachable!("only macOS maps blocks")
    }

    /// # Safety
    /// Never called: only macOS maps blocks.
    pub unsafe fn unmap(_p: *mut u8, _size: usize) {
        unreachable!("only macOS maps blocks")
    }
}

// SAFETY: every block is either the system allocator's or a mapping of its own, by its size and alignment alone
// ([`mapped`]), which `GlobalAlloc` passes back unchanged to `dealloc` and `realloc`; mappings are page-aligned, so
// they meet any alignment up to a page, and zeroed.
unsafe impl GlobalAlloc for PintailAllocator {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        if mapped(layout.size(), layout.align()) {
            return map::map(layout.size());
        }
        // SAFETY: the caller's layout, which is non-zero in size, as `GlobalAlloc::alloc` asks.
        unsafe { System.alloc(layout) }
    }

    unsafe fn alloc_zeroed(&self, layout: Layout) -> *mut u8 {
        if mapped(layout.size(), layout.align()) {
            // a new mapping is zeroed
            return map::map(layout.size());
        }
        // SAFETY: the caller's layout, as above.
        unsafe { System.alloc_zeroed(layout) }
    }

    unsafe fn dealloc(&self, p: *mut u8, layout: Layout) {
        if mapped(layout.size(), layout.align()) {
            // SAFETY: a block of this layout is a mapping of its size (`alloc`, `realloc`), which the caller frees.
            unsafe { map::unmap(p, layout.size()) };
            return;
        }
        // SAFETY: a block of this layout came from the system allocator, with this layout.
        unsafe { System.dealloc(p, layout) }
    }

    unsafe fn realloc(&self, p: *mut u8, layout: Layout, new_size: usize) -> *mut u8 {
        let (old_mapped, new_mapped) = (mapped(layout.size(), layout.align()), mapped(new_size, layout.align()));
        if !old_mapped && !new_mapped {
            // SAFETY: the system allocator's block with its layout, and the caller's new size.
            return unsafe { System.realloc(p, layout, new_size) };
        }
        // SAFETY: `new_size` is non-zero and does not overflow when rounded to the alignment, as
        // `GlobalAlloc::realloc` asks of the caller.
        let new_layout = unsafe { Layout::from_size_align_unchecked(new_size, layout.align()) };
        // SAFETY: a layout of non-zero size.
        let q = unsafe { self.alloc(new_layout) };
        if !q.is_null() {
            // SAFETY: `p` holds `layout.size()` bytes and `q` holds `new_size`, two blocks that do not overlap; the
            // old block is freed with its layout and not used again.
            unsafe {
                std::ptr::copy_nonoverlapping(p, q, layout.size().min(new_size));
                self.dealloc(p, layout);
            }
        }
        q
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Writes `byte` over `size` bytes at `p` and checks they read back.
    ///
    /// # Safety
    /// `p` holds `size` writable bytes.
    unsafe fn fill(p: *mut u8, size: usize, byte: u8) {
        // SAFETY: by the caller.
        let block = unsafe { std::slice::from_raw_parts_mut(p, size) };
        block.fill(byte);
        assert!(block.iter().all(|&b| b == byte));
    }

    #[test]
    fn blocks_of_every_size_come_and_go() {
        let a = PintailAllocator;
        for size in [8, 4096, MAPPED_FROM - 1, MAPPED_FROM, MAPPED_FROM + 1, 3 * MAPPED_FROM] {
            let layout = Layout::from_size_align(size, 16).unwrap();
            // SAFETY: a layout of non-zero size; the block is written within its size and freed with its layout.
            unsafe {
                let p = a.alloc(layout);
                assert!(!p.is_null());
                fill(p, size, 7);
                a.dealloc(p, layout);
                let z = a.alloc_zeroed(layout);
                assert!(std::slice::from_raw_parts(z, size).iter().all(|&b| b == 0));
                a.dealloc(z, layout);
            }
        }
    }

    #[test]
    fn realloc_keeps_the_bytes_across_the_threshold() {
        let a = PintailAllocator;
        let sizes = [1000, MAPPED_FROM + 10, 2 * MAPPED_FROM, MAPPED_FROM - 10, 64];
        let mut layout = Layout::from_size_align(sizes[0], 8).unwrap();
        // SAFETY: each block is the last one `realloc` gave, with the layout of its size; reads stay within the
        // bytes both sizes hold, which `realloc` keeps.
        unsafe {
            let mut p = a.alloc(layout);
            for (i, b) in std::slice::from_raw_parts_mut(p, layout.size()).iter_mut().enumerate() {
                *b = i as u8;
            }
            for &size in &sizes[1..] {
                let kept = layout.size().min(size);
                p = a.realloc(p, layout, size);
                assert!(!p.is_null());
                layout = Layout::from_size_align(size, 8).unwrap();
                let bytes = std::slice::from_raw_parts_mut(p, size);
                assert!(bytes[..kept].iter().enumerate().all(|(i, &b)| b == i as u8));
                for (i, b) in bytes.iter_mut().enumerate() {
                    *b = i as u8;
                }
            }
            a.dealloc(p, layout);
        }
    }

    #[test]
    fn aligned_blocks_are_aligned() {
        let a = PintailAllocator;
        for align in [64, 4096] {
            let layout = Layout::from_size_align(2 * MAPPED_FROM, align).unwrap();
            // SAFETY: a layout of non-zero size, freed with it.
            unsafe {
                let p = a.alloc(layout);
                assert_eq!(p as usize % align, 0);
                a.dealloc(p, layout);
            }
        }
    }
}
