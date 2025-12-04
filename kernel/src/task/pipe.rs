use crate::SpinMutex;

const PIPESIZE: usize = 512;

pub struct Pipe {
    inner: SpinMutex<PipeInner>,
}

struct PipeInner {
    data: [u8; PIPESIZE],
    nread: usize,    // number of bytes read
    nwrite: usize,   // number of bytes written
    readopen: bool,  // read fd is still open
    writeopen: bool, // write fd is still open
}
