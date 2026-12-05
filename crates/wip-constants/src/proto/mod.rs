/// The largest encoded [`Envelope`] a frame may carry, in bytes. A length prefix above this is
/// rejected before any memory is allocated for the frame.
pub const MAX_FRAME_LEN: u32 = 16 * 1024 * 1024;

/// The size of a frame's length prefix: one little-endian `u32`.
pub const LEN_PREFIX_LEN: usize = size_of::<u32>();

/// The folder that holds the .proto files, relative to wip-proto's manifest. It is the import
/// root, so files import each other as `wip/v1/<name>.proto`.
pub const PROTO_DIR: &str = "proto";

/// The .proto files to compile, relative to [`PROTO_DIR`]. Files they import are pulled in too.
pub const PROTO_FILES: [&str; 2] = ["wip/v1/envelope.proto", "wip/v1/health.proto"];
