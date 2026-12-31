//! Gives the Windows exe its icon and its version; every other target gets neither.

#[path = "../../third_party/ANTfrastructure/shared/rust/windows_icon.rs"]
mod windows_icon;
mod windows_version;

use std::env;
use std::path::PathBuf;

const BINARY: &str = "kataglyphis_observant";

fn main() {
    for name in ["OBSERVANT_ICON", "OBSERVANT_VERSION", "CATCAM_VERSION"] {
        println!("cargo:rerun-if-env-changed={name}");
    }
    let target = |key: &str| env::var(key).unwrap_or_default();
    // clippy-windows.sh lints for windows-gnu, which links nothing and has no resource compiler of its own.
    if target("CARGO_CFG_TARGET_OS") != "windows" || target("CARGO_CFG_TARGET_ENV") != "msvc" {
        return;
    }
    let icon = env::var_os("OBSERVANT_ICON").map_or_else(
        || PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../images/logo.ico"),
        PathBuf::from,
    );
    windows_icon::add_windows_icon(BINARY, &icon);
    // As `status::VERSION` reads it.
    let version = env::var("OBSERVANT_VERSION")
        .or_else(|_| env::var("CATCAM_VERSION"))
        .unwrap_or_else(|_| concat!(env!("CARGO_PKG_VERSION"), "-dev").into());
    windows_version::add_windows_version(BINARY, &version);
}
