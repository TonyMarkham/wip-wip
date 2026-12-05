//! Embeds the git short hash as `WIP_WIP_GIT_HASH`, so the version reported
//! by `/health` changes with every commit.

use std::process::Command;

const HASH_ENV: &str = "WIP_WIP_GIT_HASH";
const UNKNOWN_HASH: &str = "unknown";

fn main() {
    println!("cargo::rerun-if-changed=../../.git/HEAD");
    println!("cargo::rerun-if-changed=../../.git/refs/heads");

    let hash = match Command::new("git")
        .args(["rev-parse", "--short", "HEAD"])
        .output()
    {
        Ok(output) if output.status.success() => {
            String::from_utf8_lossy(&output.stdout).trim().to_owned()
        }
        Ok(output) => {
            println!(
                "cargo::warning=git rev-parse failed: {}",
                String::from_utf8_lossy(&output.stderr).trim()
            );
            UNKNOWN_HASH.to_owned()
        }
        Err(e) => {
            println!("cargo::warning=running git failed: {e}");
            UNKNOWN_HASH.to_owned()
        }
    };
    println!("cargo::rustc-env={HASH_ENV}={hash}");
}
