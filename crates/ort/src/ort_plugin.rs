//! Plugin execution providers: modules the family image ships outside ONNX Runtime, registered by path.
//! `GetAvailableProviders` never lists one and the by-name append never reaches one.
//! The path and registration policy is the hub's `ort_plugin_eps.rs`; this file binds it to the pinned ort.

use std::ffi::{CStr, CString, OsString};
use std::path::{Path, PathBuf};
use std::sync::OnceLock;

use crate::ort_ext::Provider;
use crate::ort_plugin_eps::{plugin_library_path, PluginDevice, PluginRegistry, RuntimeBinding};
pub use crate::ort_plugin_eps::{PluginLibrary, CUDA, MIGRAPHX, QNN, SPACEMIT};
use ort::environment::Environment;
use ort::session::builder::SessionBuilder;
use ort::AsPointer;

use crate::provider::{ProviderUnavailable, CPU_WAY_OUT};

/// Every plugin a session may ask for by its registration name.
const PLUGINS: &[&PluginLibrary] = &[&CUDA, &TENSORRT, &MIGRAPHX, &SPACEMIT, &QNN];

/// NVIDIA's TensorRT plugin; it takes the name it is registered under, the hub's, not the in-tree provider's old one.
pub const TENSORRT: PluginLibrary = PluginLibrary {
    name: "TensorRTPluginExecutionProvider",
    root_variable: "ORT_TENSORRT_EP_ROOT",
    filename: if cfg!(windows) {
        "onnxruntime_ep_tensorrt.dll"
    } else {
        "libonnxruntime_ep_tensorrt.so"
    },
    root_subdirectory: if cfg!(windows) { "" } else { "lib" },
};

/// The plugin registered under `name`, if `name` is a plugin's.
pub fn named(name: &str) -> Option<&'static PluginLibrary> {
    PLUGINS.iter().copied().find(|plugin| plugin.name == name)
}

/// Registers the plugin `name` names, its GPU probed first, for a library such as GenAI that appends it by that name.
pub fn register(name: &str) -> Result<(), String> {
    let plugin = named(name).ok_or_else(|| format!("{name} is not a plugin provider"))?;
    crate::device::register_plugin(plugin).map_err(|err| format!("{err:#}"))
}

/// The module this process would register: the image's root when it names one, else beside the loaded ONNX Runtime.
pub fn module(plugin: &'static PluginLibrary) -> anyhow::Result<PathBuf> {
    let bundled = bundled_directory()?;
    let root = advertised_root(plugin);
    match plugin_library_path(plugin, &bundled, root.as_deref()) {
        Ok(Some(path)) => Ok(path),
        Ok(None) => Err(ProviderUnavailable {
            provider: plugin.name,
            reason: missing_module(plugin, &bundled),
        }
        .into()),
        Err(reason) => Err(ProviderUnavailable {
            provider: plugin.name,
            reason,
        }
        .into()),
    }
}

/// The root an image names for the plugin, when the plugin has a variable for it.
fn advertised_root(plugin: &PluginLibrary) -> Option<OsString> {
    (!plugin.root_variable.is_empty())
        .then(|| std::env::var_os(plugin.root_variable))
        .flatten()
}

fn missing_module(plugin: &PluginLibrary, bundled: &Path) -> String {
    let variable = match plugin.root_variable {
        "" => String::new(),
        name => format!("${name} is empty or unset and "),
    };
    format!(
        "has no module {}: {variable}{} does not exist. {CPU_WAY_OUT}",
        plugin.filename,
        bundled.join(plugin.filename).display()
    )
}

/// The directory of the loaded ONNX Runtime, where a package carries the module.
fn bundled_directory() -> anyhow::Result<PathBuf> {
    let library = crate::ort_runtime::ensure_ort_loaded()?;
    library.parent().map(Path::to_path_buf).ok_or_else(|| {
        anyhow::anyhow!(
            "the loaded ONNX Runtime {} has no directory",
            library.display()
        )
    })
}

/// A plugin as a session's provider: its module registered once per process, then one of its devices appended.
pub struct PluginEp {
    plugin: &'static PluginLibrary,
    device: usize,
}

impl PluginEp {
    /// The vendor runtime's device 0.
    pub const fn first(plugin: &'static PluginLibrary) -> Self {
        Self::on(plugin, 0)
    }

    /// The device under the number the vendor's runtime gives it.
    pub const fn on(plugin: &'static PluginLibrary, device: usize) -> Self {
        Self { plugin, device }
    }

    fn append(&self, builder: &mut SessionBuilder, options: &[(&str, &str)]) -> ort::Result<()> {
        let module = module(self.plugin).map_err(|err| ort::Error::new(format!("{err:#}")))?;
        let bundled = bundled_directory().map_err(|err| ort::Error::new(format!("{err:#}")))?;
        let root = advertised_root(self.plugin);
        let device = self.device.to_string();
        let mut values = vec![("device_id", device.as_str())];
        values.extend_from_slice(options);
        // Another library of the process may have registered the name first.
        registry()
            .map_err(|err| ort::Error::new(format!("{err:#}")))?
            .append_provider_reusing_external(
                builder,
                self.plugin,
                self.device,
                &bundled,
                root.as_deref(),
                &values,
            )
            .map_err(|err| ort::Error::new(format!("{}: {err}", module.display())))
    }
}

/// Where MIGraphX keeps the compiled `model`: below `cache`, in a folder named by the model's content.
/// Its own file names cover the card, its version and the graph, but no weights: a retrained model would run the old ones.
fn compiled_model_dir(cache: &Path, model: &Path) -> std::io::Result<PathBuf> {
    let content = kataglyphis_core::config::fnv1a(&std::fs::read(model)?);
    let directory = cache
        .join("kataglyphis")
        .join("migraphx")
        .join(format!("{content:016x}"));
    std::fs::create_dir_all(&directory)?;
    Ok(directory)
}

/// Full speed at 1 % of a CPU core, measured on a Snapdragon X: "burst" polls with half a core, the default takes 3 times as long.
const QNN_OPTIONS: &[(&str, &str)] = &[("htp_performance_mode", "sustained_high_performance")];

/// The file below `cache` for `model` as the NPU's `compiler` left it, named by the content of both: another QAIRT compiles anew.
fn compiled_npu_model(cache: &Path, model: &Path, compiler: &Path) -> std::io::Result<PathBuf> {
    let content = |file: &Path| std::fs::read(file).map(|b| kataglyphis_core::config::fnv1a(&b));
    let name = format!("{:016x}-{:016x}.onnx", content(model)?, content(compiler)?);
    let directory = cache.join("kataglyphis").join("qnn");
    std::fs::create_dir_all(&directory)?;
    Ok(directory.join(name))
}

/// Whether MIGraphX kept a compiled model in `directory`.
fn holds_compiled_model(directory: &Path) -> bool {
    std::fs::read_dir(directory).is_ok_and(|mut files| {
        files.any(|file| file.is_ok_and(|file| file.path().extension() == Some("mxr".as_ref())))
    })
}

/// By name: the hub's exact `PluginLibrary` carries no `Debug`.
impl std::fmt::Debug for PluginEp {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("PluginEp")
            .field("plugin", &self.plugin.name)
            .field("device", &self.device)
            .finish()
    }
}

impl Provider for PluginEp {
    fn name(&self) -> &'static str {
        self.plugin.name
    }

    /// The module on disk makes a plugin available; `GetAvailableProviders` would always answer no.
    fn is_available(&self) -> ort::Result<bool> {
        Ok(module(self.plugin).is_ok())
    }

    fn register(&self, builder: &mut SessionBuilder) -> ort::Result<()> {
        let options = if self.plugin.name == QNN.name {
            QNN_OPTIONS
        } else {
            &[]
        };
        self.append(builder, options)
    }

    fn compiled_model(&self, model: &Path) -> Option<PathBuf> {
        if self.plugin.name != QNN.name {
            return None;
        }
        let cache = kataglyphis_core::config::user_cache_dir()?;
        let compiler = module(self.plugin).ok()?.with_file_name(if cfg!(windows) {
            "QnnHtp.dll"
        } else {
            "libQnnHtp.so"
        });
        compiled_npu_model(&cache, model, &compiler)
            .inspect_err(|err| log::warn!("the NPU will not keep the compiled model: {err}"))
            .ok()
    }

    fn register_for(&self, builder: &mut SessionBuilder, model: &Path) -> ort::Result<()> {
        if self.plugin.name != MIGRAPHX.name {
            return self.register(builder);
        }
        let Some(cache) = kataglyphis_core::config::user_cache_dir() else {
            return self.register(builder);
        };
        let directory = match compiled_model_dir(&cache, model) {
            Ok(directory) => directory,
            Err(err) => {
                log::warn!("MIGraphX will not keep the compiled model: {err}");
                return self.register(builder);
            }
        };
        if !holds_compiled_model(&directory) {
            log::info!("MIGraphX compiles the model for this card once; it can take ten minutes");
        }
        self.append(builder, &[("cache_dir", &directory.to_string_lossy())])
    }
}

/// One registry for the process's single ORT environment.
fn registry() -> anyhow::Result<&'static PluginRegistry<OrtBinding>> {
    static REGISTRY: OnceLock<PluginRegistry<OrtBinding>> = OnceLock::new();
    let environment = crate::ort_runtime::environment()?;
    Ok(REGISTRY.get_or_init(|| PluginRegistry::new(OrtBinding { environment })))
}

/// The pinned ort over the process's environment, which lives until the process ends.
struct OrtBinding {
    environment: &'static Environment,
}

/// The C API's status as a result; ORT returns either null or an owned status.
fn status_result(status: ort::sys::OrtStatusPtr) -> Result<(), String> {
    // SAFETY: the status comes from this binding's global C API and is consumed once.
    unsafe { ort::Error::result_from_status(status) }.map_err(|err| err.to_string())
}

impl RuntimeBinding for OrtBinding {
    type Options = SessionBuilder;
    type Device = *const ort::sys::OrtEpDevice;

    fn register_library(&self, name: &str, path: &Path) -> Result<(), String> {
        // The handle has no Drop: the module stays registered until the process ends.
        self.environment
            .register_ep_library(name, path)
            .map(drop)
            .map_err(|err| err.to_string())
    }

    /// The typed C API, because `Environment::devices()` drops a failed `GetEpDevices`.
    fn devices(&self) -> Result<Vec<PluginDevice<Self::Device>>, String> {
        let mut devices = std::ptr::null();
        let mut count = 0;
        // SAFETY: the live environment owns the returned array, whose pointer and length are checked below.
        status_result(unsafe {
            (ort::api().GetEpDevices)(self.environment.ptr(), &mut devices, &mut count)
        })?;
        if count == 0 {
            return Ok(Vec::new());
        }
        if devices.is_null() {
            return Err("ONNX Runtime returned a null plugin device list".into());
        }
        // SAFETY: a successful call returned a non-null array of `count` entries owned by the environment.
        let listed = unsafe { std::slice::from_raw_parts(devices, count) }
            .iter()
            .map(|&device| {
                if device.is_null() {
                    return Err("ONNX Runtime returned a null plugin device".into());
                }
                // SAFETY: the entry belongs to this environment, whose API supplies its EP name.
                let name = unsafe { (ort::api().EpDevice_EpName)(device) };
                if name.is_null() {
                    return Err("ONNX Runtime returned a plugin device without a name".into());
                }
                // SAFETY: ONNX Runtime owns this NUL-terminated name while the environment lives.
                let provider = unsafe { CStr::from_ptr(name) }
                    .to_str()
                    .map_err(|err| err.to_string())?
                    .to_owned();
                // SAFETY: the entry belongs to this environment, which owns its metadata and its hardware device.
                let (number, npu) = unsafe { (cuda_number(device), is_npu(device)) };
                Ok((number, npu, PluginDevice { provider, device }))
            })
            .collect::<Result<Vec<_>, String>>()?
            .into_iter()
            .filter(|(_, npu, listed)| usable(&listed.provider, *npu))
            .map(|(number, _, listed)| (number, listed))
            .collect();
        Ok(in_cuda_order(listed))
    }

    /// One device only: AMD's factory refuses more, and takes the card from `device_id`, not from the device.
    fn append_provider(
        &self,
        options: &mut SessionBuilder,
        device: &Self::Device,
        values: &[(&str, &str)],
    ) -> Result<(), String> {
        let strings = values
            .iter()
            .map(|(key, value)| {
                Ok((
                    CString::new(*key).map_err(|err| err.to_string())?,
                    CString::new(*value).map_err(|err| err.to_string())?,
                ))
            })
            .collect::<Result<Vec<_>, String>>()?;
        let keys: Vec<_> = strings.iter().map(|(key, _)| key.as_ptr()).collect();
        let values: Vec<_> = strings.iter().map(|(_, value)| value.as_ptr()).collect();
        // SAFETY: the builder, the environment, the device and all NUL-terminated strings stay valid for the call.
        status_result(unsafe {
            (ort::api().SessionOptionsAppendExecutionProvider_V2)(
                options.ptr_mut(),
                self.environment.ptr().cast_mut(),
                device,
                1,
                keys.as_ptr(),
                values.as_ptr(),
                keys.len(),
            )
        })
    }
}

/// The number CUDA gives the card, as its plugin and TensorRT's record it; `None` for every other provider's device.
///
/// # Safety
/// `device` must be a live entry of the environment's device list.
unsafe fn cuda_number(device: *const ort::sys::OrtEpDevice) -> Option<u32> {
    let metadata = (ort::api().EpDevice_EpMetadata)(device);
    if metadata.is_null() {
        return None;
    }
    let value = (ort::api().GetKeyValue)(metadata, c"cuda_device_id".as_ptr());
    if value.is_null() {
        return None;
    }
    CStr::from_ptr(value).to_str().ok()?.parse().ok()
}

/// # Safety
/// `device` must be a live entry of the environment's device list.
unsafe fn is_npu(device: *const ort::sys::OrtEpDevice) -> bool {
    let hardware = (ort::api().EpDevice_Device)(device);
    !hardware.is_null()
        && (ort::api().HardwareDevice_Type)(hardware)
            == ort::sys::OrtHardwareDeviceType::OrtHardwareDeviceType_NPU
}

/// Qualcomm's plugin lists the graphics unit too, which would then stand for a missing NPU.
fn usable(provider: &str, npu: bool) -> bool {
    npu || provider != QNN.name
}

/// NVIDIA's plugins list their cards in the system's order, and `cuda:1` means CUDA's; it numbers every card, without a gap.
fn in_cuda_order<D>(mut listed: Vec<(Option<u32>, PluginDevice<D>)>) -> Vec<PluginDevice<D>> {
    listed.sort_by_key(|(number, _)| *number);
    listed.into_iter().map(|(_, device)| device).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_plugin_is_found_by_its_registration_name_only() {
        assert_eq!(named("MIGraphX").unwrap().filename, MIGRAPHX.filename);
        assert!(named("MIGraphXExecutionProvider").is_none());
        assert_eq!(
            named("CUDAExecutionProvider").unwrap().filename,
            CUDA.filename
        );
        assert_eq!(PluginEp::first(&MIGRAPHX).name(), "MIGraphX");
        assert_eq!(
            named("TensorRTPluginExecutionProvider").unwrap().filename,
            TENSORRT.filename
        );
        assert_eq!(
            named("SpacemiTExecutionProvider").unwrap().root_variable,
            "ORT_SPACEMIT_EP_ROOT"
        );
        assert_eq!(
            format!("{:?}", PluginEp::on(&CUDA, 1)),
            "PluginEp { plugin: \"CUDAExecutionProvider\", device: 1 }"
        );
        // A name ending in ".virtual" would switch ONNX Runtime's virtual devices on.
        assert!(PLUGINS
            .iter()
            .all(|plugin| !plugin.name.ends_with(".virtual")));
    }

    #[test]
    fn registering_an_unknown_name_or_a_missing_module_is_refused() {
        let unknown = register("TensorrtExecutionProvider").unwrap_err();
        assert!(unknown.contains("is not a plugin provider"), "{unknown}");
        if crate::ort_runtime::ensure_ort_loaded().is_err() || module(&MIGRAPHX).is_ok() {
            return;
        }
        let missing = register("MIGraphX").unwrap_err();
        assert!(missing.contains(MIGRAPHX.filename), "{missing}");
    }

    #[test]
    fn a_missing_module_names_its_variable_only_when_it_has_one() {
        let dir = Path::new("/ort");
        assert!(
            missing_module(&MIGRAPHX, dir).contains("$ORT_AMDGPU_EP_ROOT is empty or unset and ")
        );
        let cuda = missing_module(&CUDA, dir);
        assert!(
            !cuda.contains('$') && cuda.contains(CUDA.filename),
            "{cuda}"
        );
        assert_eq!(advertised_root(&CUDA), None);
        let tensorrt = missing_module(&TENSORRT, dir);
        assert!(
            tensorrt.contains("$ORT_TENSORRT_EP_ROOT is empty or unset and ")
                && tensorrt.contains(TENSORRT.filename),
            "{tensorrt}"
        );
    }

    #[test]
    fn cards_come_in_cudas_order_not_the_systems() {
        let listed = [(None, "cpu"), (Some(1), "second"), (Some(0), "first")];
        let listed = listed.map(|(number, device)| {
            let provider = String::new();
            (number, PluginDevice { provider, device })
        });
        let order: Vec<_> = in_cuda_order(listed.into())
            .into_iter()
            .map(|d| d.device)
            .collect();
        assert_eq!(order, ["cpu", "first", "second"]);
    }

    #[test]
    fn qualcomms_plugin_offers_its_npu_only() {
        assert!(usable("QNNExecutionProvider", true));
        assert!(!usable("QNNExecutionProvider", false));
        assert!(usable("CUDAExecutionProvider", false));
        assert_eq!(
            named("QNNExecutionProvider").unwrap().filename,
            QNN.filename
        );
        assert_eq!(PluginEp::first(&CUDA).compiled_model(Path::new("m")), None);
    }

    #[test]
    fn a_model_for_the_npu_belongs_to_its_content_and_its_compiler() {
        let cache = std::env::temp_dir().join(format!("kataglyphis-qnn-{}", std::process::id()));
        std::fs::create_dir_all(&cache).unwrap();
        let (model, compiler) = (cache.join("model.onnx"), cache.join("QnnHtp.dll"));
        std::fs::write(&model, "first").unwrap();
        std::fs::write(&compiler, "2.52").unwrap();
        let file = || compiled_npu_model(&cache, &model, &compiler).unwrap();
        let first = file();
        assert_eq!(file(), first);
        assert!(first.parent().unwrap().is_dir());
        std::fs::write(&compiler, "2.53").unwrap();
        let newer = file();
        assert_ne!(newer, first);
        std::fs::write(&model, "other").unwrap();
        assert_ne!(file(), newer);
        std::fs::remove_file(&compiler).unwrap();
        assert!(compiled_npu_model(&cache, &model, &compiler).is_err());
        std::fs::remove_dir_all(cache).unwrap();
    }

    #[test]
    fn a_compiled_model_belongs_to_the_model_s_content_not_its_name() {
        let cache = std::env::temp_dir().join(format!("kataglyphis-mxr-{}", std::process::id()));
        std::fs::create_dir_all(&cache).unwrap();
        let model = cache.join("model.onnx");
        std::fs::write(&model, "first").unwrap();
        let first = compiled_model_dir(&cache, &model).unwrap();
        assert!(!holds_compiled_model(&first));
        std::fs::write(first.join("a.mxr"), "").unwrap();
        assert!(holds_compiled_model(
            &compiled_model_dir(&cache, &model).unwrap()
        ));
        std::fs::write(&model, "other").unwrap();
        assert!(!holds_compiled_model(
            &compiled_model_dir(&cache, &model).unwrap()
        ));
        std::fs::remove_dir_all(cache).unwrap();
    }

    /// The CPU provider's device stands in: a plugin lists a device only on its own hardware.
    #[test]
    fn the_binding_lists_and_appends_a_real_device() {
        if crate::ort_runtime::ensure_ort_loaded().is_err() {
            return;
        }
        let binding = OrtBinding {
            environment: crate::ort_runtime::environment().unwrap(),
        };
        let devices = binding.devices().unwrap();
        let cpu = devices
            .iter()
            .find(|device| device.provider == "CPUExecutionProvider")
            .expect("ONNX Runtime always lists its CPU device");
        let mut builder = crate::ort_runtime::session_builder().unwrap();
        binding
            .append_provider(&mut builder, &cpu.device, &[])
            .unwrap();
        let refused = binding
            .append_provider(&mut builder, &cpu.device, &[("no\0key", "1")])
            .unwrap_err();
        assert!(refused.contains("nul"), "{refused}");
    }
}
