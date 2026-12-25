//! What the demo keeps from one visit to the next: the page's local storage.

use kataglyphis_render_core::text_store::TextStore;

/// The folder the user's defaults lie in, as natively.
pub const SETTINGS: &str = "kataglyphis";
/// The folder of the scenes' saved views.
pub const VIEWS: &str = "kataglyphis/views";

/// The page's storage, whose keys are paths below this folder.
pub struct BrowserStore(pub &'static str);

impl BrowserStore {
    /// A page may be refused its storage, in a private window for one.
    fn storage() -> Result<web_sys::Storage, String> {
        let window = web_sys::window().ok_or("there is no page")?;
        match window.local_storage() {
            Ok(storage) => storage.ok_or_else(|| "this page has no storage".to_owned()),
            Err(err) => Err(format!("{err:?}")),
        }
    }
}

impl TextStore for BrowserStore {
    fn read(&self, stem: &str) -> Result<Option<String>, String> {
        let read = Self::storage()?.get_item(&self.place(stem));
        read.map_err(|err| format!("{err:?}"))
    }

    fn write(&self, stem: &str, text: &str) -> Result<(), String> {
        let written = Self::storage()?.set_item(&self.place(stem), text);
        written.map_err(|err| format!("{err:?}"))
    }

    fn remove(&self, stem: &str) -> Result<(), String> {
        let removed = Self::storage()?.remove_item(&self.place(stem));
        removed.map_err(|err| format!("{err:?}"))
    }

    fn place(&self, stem: &str) -> String {
        format!("{}/{stem}.json", self.0)
    }
}
