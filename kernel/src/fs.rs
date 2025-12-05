pub mod file;

// On-disk file system format.
// Both the kernel and user programs use this header file.

pub const ROOTINO: usize = 1; // root i-number
pub const BSIZE: usize = 1024; // block size

// Disk layout:
// [ boot block | super block | log | inode blocks |
//                                          free bit map | data blocks]
//
// mkfs computes the super block and builds an initial file system. The
// super block describes the disk layout:

#[repr(C)]
struct SuperBlock {
    magic: u32,      // Must be FSMAGIC
    size: u32,       // Size of file system image (blocks)
    nblocks: u32,    // Number of data blocks
    ninodes: u32,    // Number of inodes.
    nlog: u32,       // Number of log blocks
    logstart: u32,   // Block number of first log block
    inodestart: u32, // Block number of first inode block
    bmapstart: u32,  // Block number of first free map block
}

const FSMAGIC: usize = 0x10203040;

pub const NDIRECT: usize = 12;
pub const NINDIRECT: usize = BSIZE / 4; //sizeof(uint)
pub const MAXFILE: usize = NDIRECT + NINDIRECT;

// On-disk inode structure
#[repr(C)]
struct DInode {
    ty: u8,                    // File type
    major: u8,                 // Major device number (T_DEVICE only)
    minor: u8,                 // Minor device number (T_DEVICE only)
    nlink: u8,                 // Number of links to inode in file system
    size: u32,                 // Size of file (bytes)
    addrs: [u32; NDIRECT + 1], // Data block addresses
}

// Inodes per block.
const IPB: usize = BSIZE / size_of::<DInode>();

// Block containing inode i
// #define IBLOCK(i, sb)     ((i) / IPB + sb.inodestart)

// Bitmap bits per block
const BPB: usize = BSIZE * 8;

// Block of free map containing bit for block b
// #define BBLOCK(b, sb) ((b)/BPB + sb.bmapstart)

// Directory is a file containing a sequence of dirent structures.
const DIRSIZ: usize = 14;

struct Dirent {
    inum: u32,
    name: [u8; DIRSIZ],
}

// todo!()
