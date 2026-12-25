//! `instant`'s one item llguidance's `wasm` feature uses, `Instant`, from web-time: the browser's
//! `performance.now()` on wasm32, std's clock elsewhere. See ../PATCHED.md.

pub use web_time::{Duration, Instant};
