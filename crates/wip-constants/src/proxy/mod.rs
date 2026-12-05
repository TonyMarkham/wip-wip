/// The size of the buffer each copy direction reads into, in bytes.
pub const BUFFER_LEN: usize = 16 * 1024;

/// The name of the thread that copies stdin to the socket, shown in panics and debuggers.
pub const UPSTREAM_THREAD_NAME: &str = "wip-proxy-stdin";
