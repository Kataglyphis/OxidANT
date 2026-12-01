//! A glTF's credit and active camera, and a file's `ATTRIBUTION.txt` fallback, read by kataglyphis_assets so the C++ engine's loader reads the same.

// Linked, not copied, in the docs: a copied type carries tracing's dead dispatcher link (docs/ci.md).
#[doc(no_inline)]
pub use kataglyphis_assets::scene_meta::SceneMeta;
#[cfg(not(target_arch = "wasm32"))]
#[doc(no_inline)]
pub use kataglyphis_assets::scene_meta::{credit, file_credit};
