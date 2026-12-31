//! The Renderer tab's adapter list, in the C++ namespace `kataglyphis::oxidant::adapters`: each device's row and the
//! device a saved name chooses, both `kataglyphis_render_core::adapter_list`'s.

use kataglyphis_render_core::adapter_list::{self, ListedAdapter};

use crate::{guarded, nothing};

#[cxx::bridge(namespace = "kataglyphis::oxidant::adapters")]
pub mod ffi {
    /// `entry` is what the list shows, `saved` what a restart passes to `--adapter`.
    #[derive(Clone, Debug, Default, PartialEq)]
    struct AdapterRow {
        entry: String,
        saved: String,
    }

    /// `found` is false when no device is usable. `unmatched_request` is a name nothing matched, and `stand_in` one of
    /// several identical cards that is gone, for which another runs.
    #[derive(Clone, Copy, Debug, Default, PartialEq)]
    struct AdapterChoice {
        found: bool,
        index: usize,
        unmatched_request: bool,
        stand_in: bool,
    }

    extern "Rust" {
        type AdapterList;

        fn new_adapter_list() -> Box<AdapterList>;
        /// Adds the next device Vulkan lists: its UTF-8 label with the API, its PCI bus id or nothing, whether the
        /// engine can use it and whether it is of `--gpu`'s kind. A lower rank is preferred.
        fn add_adapter(
            self: &mut AdapterList,
            label: &[u8],
            id: &[u8],
            usable: bool,
            asked_kind: bool,
            rank: u32,
        );
        fn adapter_rows(self: &AdapterList) -> Vec<AdapterRow>;
        /// The device a UTF-8 `--adapter` names, else the best one; an empty name asks for none.
        fn choose_adapter(self: &AdapterList, name: &[u8]) -> AdapterChoice;
    }
}

/// The devices in the order Vulkan lists them, held by the C++ side for one choice.
#[derive(Default)]
pub struct AdapterList(Vec<ListedAdapter>);

/// Cannot panic; `guarded` keeps the bridge's contract all the same, as for every call.
pub fn new_adapter_list() -> Box<AdapterList> {
    guarded(Box::default, nothing)
}

impl AdapterList {
    pub fn add_adapter(
        &mut self,
        label: &[u8],
        id: &[u8],
        usable: bool,
        asked_kind: bool,
        rank: u32,
    ) {
        guarded(
            || {
                self.0.push(ListedAdapter {
                    label: String::from_utf8_lossy(label).into_owned(),
                    id: String::from_utf8_lossy(id).into_owned(),
                    usable,
                    asked_kind,
                    rank,
                });
            },
            nothing,
        );
    }

    pub fn adapter_rows(&self) -> Vec<ffi::AdapterRow> {
        guarded(
            || {
                adapter_list::rows(&self.0)
                    .into_iter()
                    .map(|row| ffi::AdapterRow {
                        entry: row.entry,
                        saved: row.saved,
                    })
                    .collect()
            },
            nothing,
        )
    }

    pub fn choose_adapter(&self, name: &[u8]) -> ffi::AdapterChoice {
        guarded(
            || {
                let name = String::from_utf8_lossy(name);
                let name = Some(name.as_ref()).filter(|name| !name.is_empty());
                adapter_list::choose(&self.0, name).map_or_else(Default::default, |choice| {
                    ffi::AdapterChoice {
                        found: true,
                        index: choice.index,
                        unmatched_request: choice.unmatched_request,
                        stand_in: choice.stand_in,
                    }
                })
            },
            nothing,
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const CARD: &[u8] = b"NVIDIA GeForce RTX 4090 (Vulkan)";

    /// Two identical cards of `--gpu`'s kind and an integrated GPU that is not, which ranks before them.
    fn listed() -> Box<AdapterList> {
        let mut list = new_adapter_list();
        list.add_adapter(CARD, b"0000:01:00.0", true, true, 1);
        list.add_adapter(CARD, b"0000:41:00.0", true, true, 1);
        list.add_adapter(b"Intel(R) UHD Graphics (Vulkan)", b"", true, false, 0);
        list
    }

    fn found(index: usize) -> ffi::AdapterChoice {
        ffi::AdapterChoice {
            found: true,
            index,
            ..ffi::AdapterChoice::default()
        }
    }

    #[test]
    fn the_rows_are_render_cores() {
        let rows = listed().adapter_rows();
        let row = |entry: &str, saved: &str| ffi::AdapterRow {
            entry: entry.to_owned(),
            saved: saved.to_owned(),
        };
        assert_eq!(
            rows[1..],
            [
                row(
                    "NVIDIA GeForce RTX 4090 (Vulkan) #2",
                    "NVIDIA GeForce RTX 4090 (Vulkan) [0000:41:00.0]"
                ),
                row(
                    "Intel(R) UHD Graphics (Vulkan)",
                    "Intel(R) UHD Graphics (Vulkan)"
                ),
            ]
        );
    }

    #[test]
    fn the_choice_is_render_cores_field_for_field() {
        let list = listed();
        let saved = list.adapter_rows()[1].saved.clone();
        assert_eq!(list.choose_adapter(saved.as_bytes()), found(1));
        assert_eq!(list.choose_adapter(b"uhd"), found(2));
        assert_eq!(list.choose_adapter(b""), found(0), "of --gpu's kind");
        let unmatched = ffi::AdapterChoice {
            unmatched_request: true,
            ..found(0)
        };
        assert_eq!(list.choose_adapter(b"radeon"), unmatched);
        assert_eq!(list.choose_adapter(b"\xff"), unmatched, "not UTF-8");
        let gone = [CARD, b" [0000:81:00.0]"].concat();
        let stand_in = ffi::AdapterChoice {
            stand_in: true,
            ..found(0)
        };
        assert_eq!(list.choose_adapter(&gone), stand_in);
    }

    #[test]
    fn a_list_without_a_usable_device_finds_none() {
        let mut list = new_adapter_list();
        list.add_adapter(CARD, b"", false, true, 0);
        assert_eq!(list.choose_adapter(b"4090"), ffi::AdapterChoice::default());
    }
}
