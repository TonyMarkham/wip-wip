//! Compiles `proto/wipwip.proto` with protox, a protobuf compiler written in
//! Rust, so building needs no `protoc` install. prost-build then generates
//! the Rust types from the compiled descriptors.

use std::error::Error;

const PROTO_DIR: &str = "proto";
const PROTO_FILE: &str = "proto/wipwip.proto";
/// Messages that hold a secret. prost's derived `Debug` would print it, so
/// these get a hand-written one in `src/` instead.
const SECRET_MESSAGES: [&str; 1] = [".wipwip.Login"];

fn main() -> Result<(), Box<dyn Error>> {
    println!("cargo:rerun-if-changed={PROTO_DIR}");
    let descriptors = protox::compile([PROTO_FILE], [PROTO_DIR])?;
    prost_build::Config::new()
        .skip_debug(SECRET_MESSAGES)
        .compile_fds(descriptors)?;
    Ok(())
}
