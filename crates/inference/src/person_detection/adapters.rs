//! Which graphics cards a provider can run on, and the number ONNX Runtime knows each by.
//! The telemetry's WMI adapter rows carry neither a name nor that number, so the cards come from DXGI and CUDA here.

/// A graphics card under the number a provider's `device_id` takes.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct Adapter {
    pub(super) id: i32,
    pub(super) name: String,
}

/// A device's name and, when a driver tells it, its card's.
pub(super) type Entry = (String, Option<String>);

/// `provider`'s entries: its plain name for the `default` card, then `provider:N` for every other one.
/// With several cards and no known default only the plain name stays, since a number might name the same card twice.
pub(super) fn entries(provider: &str, adapters: &[Adapter], default: Option<i32>) -> Vec<Entry> {
    let default = match (adapters, default) {
        ([only], None) => Some(only.id),
        (_, default) => default,
    };
    let named = adapters.iter().find(|a| Some(a.id) == default);
    let plain = (provider.to_owned(), named.map(|a| a.name.clone()));
    let others = adapters
        .iter()
        .filter(|a| default.is_some_and(|default| a.id != default))
        .map(|a| (format!("{provider}:{}", a.id), Some(a.name.clone())));
    std::iter::once(plain).chain(others).collect()
}

/// The entries of one of `device::NAMED`; a provider whose numbering nobody checked, as MIGraphX's, has one.
pub(super) fn entries_of(provider: &str) -> Vec<Entry> {
    match provider {
        // CUDA's runtime, which both plugins give the number to, and its driver count the cards alike; ORT's default is card 0.
        "cuda" | "tensorrt" => {
            let cards = kataglyphis_ort::cuda_cards().into_iter();
            let cards: Vec<_> = cards.map(|(id, name)| Adapter { id, name }).collect();
            entries(provider, &cards, Some(0))
        }
        #[cfg(windows)]
        "directml" => entries(provider, &directml::cards(), directml::default_id()),
        _ => entries(provider, &[], None),
    }
}

/// A card as DXGI lists it.
#[cfg(any(windows, test))]
#[derive(Debug, Clone, PartialEq, Eq)]
struct Listed {
    description: String,
    luid: (u32, i32),
    software: bool,
}

/// The hardware cards of a DXGI list, each under its place in it: ORT hands `device_id` to `EnumAdapters1`, which counts
/// the software ones too, and refuses those. A card listed twice keeps its first place.
#[cfg(any(windows, test))]
fn hardware(listed: &[Listed]) -> Vec<((u32, i32), Adapter)> {
    let mut cards: Vec<((u32, i32), Adapter)> = Vec::new();
    for (id, card) in (0..).zip(listed) {
        if !card.software && cards.iter().all(|(luid, _)| *luid != card.luid) {
            let name = card.description.trim().to_owned();
            cards.push((card.luid, Adapter { id, name }));
        }
    }
    cards
}

#[cfg(windows)]
mod directml {
    use std::ffi::c_void;

    use libloading::os::windows::{Library, LOAD_LIBRARY_SEARCH_SYSTEM32};
    use windows::core::{Interface, GUID, HRESULT};
    use windows::Win32::Foundation::LUID;
    use windows::Win32::Graphics::DXCore::{
        HighPerformance, IDXCoreAdapter, IDXCoreAdapterFactory, IDXCoreAdapterList, InstanceLuid,
        IsHardware, DXCORE_ADAPTER_ATTRIBUTE_D3D12_CORE_COMPUTE,
        DXCORE_ADAPTER_ATTRIBUTE_D3D12_GRAPHICS,
    };
    use windows::Win32::Graphics::Dxgi::{IDXGIFactory1, DXGI_ADAPTER_FLAG_SOFTWARE};

    use super::{hardware, Adapter, Listed};

    /// `DXCORE_ADAPTER_ATTRIBUTE_D3D12_GENERIC_ML`, which the `windows` crate does not carry yet.
    const GENERIC_ML: GUID = GUID::from_u128(0xb71b0d41_1088_422f_a27c_0250b7d3a988);
    /// Microsoft's Basic Render Driver, which ORT refuses beside every adapter flagged as software.
    const BASIC_RENDER_DRIVER: (u32, u32) = (0x1414, 0x8c);

    /// Every hardware card, under the number `KATAGLYPHIS_DIRECTML_DEVICE_ID` takes.
    pub(super) fn cards() -> Vec<Adapter> {
        hardware(&listed())
            .into_iter()
            .map(|(_, card)| card)
            .collect()
    }

    /// The card plain `directml` runs on: the variable's, else the one ORT picks by itself.
    pub(super) fn default_id() -> Option<i32> {
        if let Ok(Some(id)) = kataglyphis_ort::device::directml_device_id() {
            return Some(id);
        }
        let picked = preferred()?;
        hardware(&listed())
            .into_iter()
            .find(|(luid, _)| *luid == picked)
            .map(|(_, card)| card.id)
    }

    /// The adapters in `EnumAdapters1`'s order, the software ones too.
    fn listed() -> Vec<Listed> {
        // SAFETY: dxgi.dll exports the function with the signature `create` calls.
        let Some(factory) =
            (unsafe { create::<IDXGIFactory1>("dxgi.dll", b"CreateDXGIFactory1\0") })
        else {
            return Vec::new();
        };
        // SAFETY: plain calls on a live factory; the list ends at the first index it refuses.
        (0..)
            .map_while(|index| unsafe { factory.EnumAdapters1(index) }.ok())
            .map(|adapter| {
                let Ok(desc) = (unsafe { adapter.GetDesc1() }) else {
                    // Kept, so the ones after it keep their numbers.
                    return Listed {
                        description: String::new(),
                        luid: (0, 0),
                        software: true,
                    };
                };
                let end = desc.Description.iter().position(|&c| c == 0);
                let text = &desc.Description[..end.unwrap_or(desc.Description.len())];
                Listed {
                    description: String::from_utf16_lossy(text),
                    luid: key(desc.AdapterLuid),
                    software: desc.Flags & DXGI_ADAPTER_FLAG_SOFTWARE.0 as u32 != 0
                        || (desc.VendorId, desc.DeviceId) == BASIC_RENDER_DRIVER,
                }
            })
            .collect()
    }

    /// The adapter ORT v1.31.1 takes without a number, by the calls of its `dml_provider_factory.cc`: DXCore's machine
    /// learning adapters, the fastest first, and of those the first hardware one that draws.
    fn preferred() -> Option<(u32, i32)> {
        // SAFETY: dxcore.dll exports the function with the signature `create` calls, and every buffer has the size its property has.
        unsafe {
            let factory =
                create::<IDXCoreAdapterFactory>("dxcore.dll", b"DXCoreCreateAdapterFactory\0")?;
            let of = |attribute| {
                factory
                    .CreateAdapterList::<IDXCoreAdapterList>(&[attribute])
                    .ok()
            };
            let mut list = of(GENERIC_ML)?;
            if list.GetAdapterCount() == 0 {
                list = of(DXCORE_ADAPTER_ATTRIBUTE_D3D12_CORE_COMPUTE)?;
            }
            list.Sort(&[HighPerformance]).ok()?;
            (0..list.GetAdapterCount())
                .filter_map(|index| list.GetAdapter::<IDXCoreAdapter>(index).ok())
                .find(|adapter| {
                    let mut real = false;
                    let asked = adapter.GetProperty(IsHardware, 1, (&raw mut real).cast());
                    asked.is_ok()
                        && real
                        && adapter.IsAttributeSupported(&DXCORE_ADAPTER_ATTRIBUTE_D3D12_GRAPHICS)
                })
                .and_then(|adapter| {
                    let mut luid = LUID::default();
                    let size = std::mem::size_of::<LUID>();
                    adapter
                        .GetProperty(InstanceLuid, size, (&raw mut luid).cast())
                        .ok()?;
                    Some(key(luid))
                })
        }
    }

    fn key(luid: LUID) -> (u32, i32) {
        (luid.LowPart, luid.HighPart)
    }

    /// Calls a factory function at run time, so no binary of the workspace needs the DLL to start.
    ///
    /// # Safety
    /// `symbol` must be a `HRESULT fn(REFIID, void**)` of `library`.
    unsafe fn create<T: Interface>(library: &str, symbol: &[u8]) -> Option<T> {
        type Create = unsafe extern "system" fn(*const GUID, *mut *mut c_void) -> HRESULT;
        let library = Library::load_with_flags(library, LOAD_LIBRARY_SEARCH_SYSTEM32).ok()?;
        let function = *library.get::<Create>(symbol).ok()?;
        let mut object = std::ptr::null_mut();
        let made = function(&T::IID, &raw mut object);
        // The object's code lives in the DLL, so the DLL stays loaded.
        std::mem::forget(library);
        made.ok().ok()?;
        (!object.is_null()).then(|| T::from_raw(object))
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        /// Whatever this machine has: the default is one of the cards, and no number appears twice.
        #[test]
        fn the_default_card_is_one_of_the_listed_ones() {
            let cards = cards();
            println!("cards: {cards:?}, default: {:?}", default_id());
            let mut ids: Vec<i32> = cards.iter().map(|c| c.id).collect();
            ids.dedup();
            assert_eq!(ids.len(), cards.len());
            if let (Some(id), None) = (
                default_id(),
                std::env::var_os("KATAGLYPHIS_DIRECTML_DEVICE_ID"),
            ) {
                assert!(ids.contains(&id), "{id} is not in {cards:?}");
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn adapter(id: i32, name: &str) -> Adapter {
        Adapter {
            id,
            name: name.into(),
        }
    }

    fn entry(name: &str, adapter: Option<&str>) -> Entry {
        (name.into(), adapter.map(str::to_owned))
    }

    #[test]
    fn one_card_keeps_the_plain_name_and_none_names_nothing() {
        let one = [adapter(0, "RTX 2080")];
        let plain = [entry("directml", Some("RTX 2080"))];
        assert_eq!(entries("directml", &one, Some(0)), plain);
        assert_eq!(entries("directml", &one, None), plain);
        assert_eq!(entries("cuda", &[], Some(0)), [entry("cuda", None)]);
    }

    #[test]
    fn a_further_card_gets_its_number_and_the_default_keeps_the_plain_name() {
        let two = [adapter(0, "UHD 770"), adapter(2, "RTX 2080")];
        assert_eq!(
            entries("directml", &two, Some(2)),
            [
                entry("directml", Some("RTX 2080")),
                entry("directml:0", Some("UHD 770"))
            ]
        );
        // The variable names a card that is gone: the plain name says no card, and each real one has its own entry.
        assert_eq!(
            entries("directml", &two, Some(7)),
            [
                entry("directml", None),
                entry("directml:0", Some("UHD 770")),
                entry("directml:2", Some("RTX 2080"))
            ]
        );
    }

    #[test]
    fn several_cards_without_a_known_default_stay_one_entry() {
        let two = [adapter(0, "UHD 770"), adapter(1, "RTX 2080")];
        assert_eq!(entries("directml", &two, None), [entry("directml", None)]);
    }

    #[test]
    fn a_software_adapter_is_left_out_and_the_others_keep_their_place() {
        let listed = |description: &str, luid: u32, software| Listed {
            description: description.into(),
            luid: (luid, 0),
            software,
        };
        let cards = hardware(&[
            listed("Microsoft Basic Render Driver", 1, true),
            listed("NVIDIA GeForce RTX 2080 ", 2, false),
            listed("NVIDIA GeForce RTX 2080", 2, false),
            listed("AMD Radeon", 3, false),
        ]);
        assert_eq!(
            cards,
            [
                ((2, 0), adapter(1, "NVIDIA GeForce RTX 2080")),
                ((3, 0), adapter(3, "AMD Radeon"))
            ]
        );
    }

    #[test]
    fn a_provider_nobody_mapped_has_one_entry_without_a_card() {
        for provider in ["cpu", "migraphx", "xnnpack", "dnnl"] {
            assert_eq!(entries_of(provider), [entry(provider, None)]);
        }
    }
}
