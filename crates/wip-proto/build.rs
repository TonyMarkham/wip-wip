//! Compiles the .proto files with protox and generates the Rust types with prost-build, so no
//! `protoc` install is needed.

use wip_constants::{PROTO_DIR, PROTO_FILES};

use std::process::ExitCode;

fn main() -> ExitCode {
    println!("cargo::rerun-if-changed={PROTO_DIR}");

    let descriptors = match protox::compile(PROTO_FILES, [PROTO_DIR]) {
        Ok(descriptors) => descriptors,
        Err(e) => {
            eprintln!("failed to compile the .proto files in {PROTO_DIR}: {e}");
            return ExitCode::FAILURE;
        }
    };

    if let Err(e) = prost_build::Config::new().compile_fds(descriptors) {
        eprintln!("failed to generate Rust code from the .proto files in {PROTO_DIR}: {e}");
        return ExitCode::FAILURE;
    }

    ExitCode::SUCCESS
}
