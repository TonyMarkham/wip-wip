//! Compiles `proto/wipwip.proto` with protox, a protobuf compiler written in
//! Rust, so building needs no `protoc` install. prost-build then generates
//! the Rust types from the compiled descriptors.

use std::error::Error;

const PROTO_DIR: &str = "proto";
const PROTO_FILE: &str = "proto/wipwip.proto";

fn main() -> Result<(), Box<dyn Error>> {
    println!("cargo:rerun-if-changed={PROTO_DIR}");
    let descriptors = protox::compile([PROTO_FILE], [PROTO_DIR])?;
    prost_build::Config::new().compile_fds(descriptors)?;
    Ok(())
}
