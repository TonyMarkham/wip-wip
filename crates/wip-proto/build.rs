//! Compiles the .proto files with protox and generates the Rust types with prost-build, so no
//! `protoc` install is needed.

use std::process::ExitCode;

/// The folder that holds the .proto files, relative to this crate's manifest. It is the import
/// root, so files import each other as `wip/v1/<name>.proto`.
const PROTO_DIR: &str = "proto";

/// The .proto files to compile, relative to [`PROTO_DIR`]. Files they import are pulled in too.
const PROTO_FILES: [&str; 2] = ["wip/v1/envelope.proto", "wip/v1/health.proto"];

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
