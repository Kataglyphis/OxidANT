//! What the engine reports about OxidANT, in the C++ namespace `kataglyphis::oxidant::accel::diagnostics`: its
//! version, which a package's `--version` smoke test prints, and the log records bridged calls leave on their thread,
//! which the engine drains into its own log after each call.

use kataglyphis_bridge_support::log_records;

use crate::{guarded, nothing};

#[allow(unsafe_code)]
#[cxx::bridge(namespace = "kataglyphis::oxidant::accel::diagnostics")]
pub mod ffi {
    /// The `log` crate's levels and numbers.
    #[derive(Debug)]
    enum LogLevel {
        Error = 1,
        Warn = 2,
        Info = 3,
        Debug = 4,
        Trace = 5,
    }

    /// One record a bridged call logged.
    #[derive(Debug, PartialEq)]
    struct LogRecord {
        level: LogLevel,
        /// The module that logged it, such as `kataglyphis_text::genai`.
        target: String,
        message: String,
    }

    extern "Rust" {
        /// OxidANT's version, the one its workspace `Cargo.toml` names.
        fn oxidant_version() -> String;
        /// Takes the records the calling thread's bridged calls logged at info and above, oldest first.
        fn take_log_records() -> Vec<LogRecord>;
    }
}

/// Never unwinds into C++, like every bridged call.
pub fn oxidant_version() -> String {
    guarded(|| env!("CARGO_PKG_VERSION").to_owned(), nothing)
}

/// The records wait per thread, so the engine logs each one on the thread whose call made it.
pub fn take_log_records() -> Vec<ffi::LogRecord> {
    guarded(
        || log_records::take().into_iter().map(record).collect(),
        nothing,
    )
}

// `record` for this file's own `ffi` types, and the tests both bridges run.
kataglyphis_bridge_support::bridge_log_records!();
