//! The memory of the screen. Writing to its file also works, but then many screens make it wait for the
//! next time that they are drawn, and half of the frames are lost.
use std::fs::File;
use std::io;
use std::os::fd::AsRawFd;
use std::ptr::{self, NonNull};

pub struct Memory {
    first: NonNull<u8>,
    size: usize,
}

impl Memory {
    pub fn open(file: &File, size: usize) -> io::Result<Memory> {
        let access = libc::PROT_READ | libc::PROT_WRITE;
        // SAFETY: the place is chosen by the system, and nothing else uses it
        let first =
            unsafe { libc::mmap(ptr::null_mut(), size, access, libc::MAP_SHARED, file.as_raw_fd(), 0) };
        if first == libc::MAP_FAILED {
            return Err(io::Error::last_os_error());
        }
        let first = NonNull::new(first.cast()).ok_or(io::ErrorKind::Unsupported)?;
        Ok(Memory { first, size })
    }

    pub fn write(&mut self, position: usize, bytes: &[u8]) {
        assert!(position.checked_add(bytes.len()).is_some_and(|end| end <= self.size));
        // SAFETY: it is inside, and the bytes are from another part of the memory
        unsafe { ptr::copy_nonoverlapping(bytes.as_ptr(), self.first.as_ptr().add(position), bytes.len()) };
    }
}

impl Drop for Memory {
    fn drop(&mut self) {
        // SAFETY: nobody can use it any more
        unsafe { libc::munmap(self.first.as_ptr().cast(), self.size) };
    }
}
