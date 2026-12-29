//! Bind the command-line tool to the app's build channel and version. A file name or a run-time variable cannot opt in.
#[path = "../cadcraft/src/build_channel.rs"]
#[allow(dead_code)] // The app's build script and tests use the rest.
mod build_channel;

fn main() -> Result<(), String> {
    use std::env::{self, VarError};
    println!("cargo:rerun-if-changed=build.rs");
    println!("cargo:rerun-if-changed=../cadcraft/src/build_channel.rs");
    println!("cargo:rerun-if-env-changed=CADCRAFT_BUILD_CHANNEL");
    println!("cargo:rerun-if-env-changed=CADCRAFT_VERSION");
    println!("cargo:rerun-if-env-changed=CADCRAFT_BUILD_LABEL");
    let nightly = match env::var("CADCRAFT_BUILD_CHANNEL").as_deref() {
        Ok("nightly-v1") => true,
        Ok("stable" | "") | Err(VarError::NotPresent) => false,
        _ => return Err("unsupported CADCRAFT_BUILD_CHANNEL (expected stable or nightly-v1)".into()),
    };
    // The rule the app's build script uses, downstream label included.
    let package = env::var("CARGO_PKG_VERSION").map_err(|_| "Missing package version")?;
    let (feed, label) = (env::var("CADCRAFT_VERSION").ok(), env::var("CADCRAFT_BUILD_LABEL").ok());
    let built = build_channel::built_version(nightly, &package, feed.as_deref(), label.as_deref())?;
    let (command, display, version) = if nightly {
        ("aha-datum-nightly-cli", "Aha Datum Nightly", built)
    } else {
        ("aha-datum-cli", "Aha Datum", built)
    };
    println!("cargo:rustc-env=AHA_CLI_COMMAND={command}");
    println!("cargo:rustc-env=AHA_CLI_DISPLAY={display}");
    println!("cargo:rustc-env=AHA_CLI_VERSION={version}");
    println!("cargo:rustc-env=AHA_CLI_CHANNEL={}", if nightly { "nightly" } else { "stable" });
    Ok(())
}
