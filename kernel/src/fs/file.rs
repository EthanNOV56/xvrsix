use crate::{config::NDEV, fs::NDIRECT, sync::sleepmutex::SleepMutex};

use alloc::sync::Arc;
use lazy_static::lazy_static;

lazy_static! {
    static ref DEVSW: [DevSw; NDEV] = [const { DevSw::new() }; NDEV];
}

enum FileType {
    FdNone,
    FdPipe,
    FdInode,
    FdDevice,
}

pub struct File {
    ty: FileType,
    ref_count: u32,
    readable: bool,
    writable: bool,
    // pipe: *mut Pipe, // FD_PIPE
    ip: Arc<Inode>, // FD_INODE and FD_DEVICE
    off: u64,       // FD_INODE
    major: u16,     // FD_DEVICE
}

const fn major(dev: usize) -> usize {
    (dev >> 16) & 0xFFFF
}

const fn minor(dev: usize) -> usize {
    dev & 0xFFFF
}

const fn mkdev(major: usize, minor: usize) -> usize {
    (major << 16) | minor
}

pub struct Inode {
    dev: usize,
    inum: usize,
    ref_cnt: u32,
    lock: SleepMutex<InodeInner>,
}

struct InodeInner {
    valid: i32,
    ty: u16,
    major: u16,
    minor: u16,
    nlink: u16,
    size: u32,
    addrs: [u32; NDIRECT + 1],
}

// map major device number to device functions.
pub struct DevSw {
    pub read: fn(i: usize, j: usize, k: usize) -> usize,
    pub write: fn(i: usize, j: usize, k: usize) -> usize,
}

impl DevSw {
    const fn new() -> Self {
        DevSw {
            read: |i, j, k| 0,
            write: |i, j, k| 0,
        }
    }
}

pub const CONSOLE: usize = 1;
