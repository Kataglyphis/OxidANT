// SPDX-License-Identifier: MIT

use std::collections::BTreeMap;
use std::ffi::OsStr;
use std::fs;
use std::io::ErrorKind;
use std::path::{Path, PathBuf};
use std::sync::Mutex;

pub struct PluginLibrary {
    pub name: &'static str,
    /// Empty for a plugin that lies only beside ONNX Runtime.
    pub root_variable: &'static str,
    pub filename: &'static str,
    pub root_subdirectory: &'static str,
}

pub const MIGRAPHX: PluginLibrary = PluginLibrary {
    name: "MIGraphX",
    root_variable: "ORT_AMDGPU_EP_ROOT",
    filename: if cfg!(windows) {
        "migraphx-ep.dll"
    } else {
        "libmigraphx-ep.so"
    },
    root_subdirectory: if cfg!(windows) { "" } else { "lib" },
};

pub const CUDA: PluginLibrary = PluginLibrary {
    name: "CUDAExecutionProvider",
    root_variable: "",
    filename: if cfg!(windows) {
        "onnxruntime_providers_cuda.dll"
    } else {
        "libonnxruntime_providers_cuda.so"
    },
    root_subdirectory: "",
};

/// What ONNX Runtime writes when another library took the name; other errors hold the last two words too.
pub const ALREADY_REGISTERED_ERROR: &str = "EP library is already registered";

/// What ONNX Runtime writes when the card has no CUDA kernel; the plugin leaves out the error's name.
pub const CUDA_NO_KERNEL_ERRORS: [&str; 2] = [
    "no kernel image is available",
    "cudaErrorNoKernelImageForDevice",
];

pub fn lacks_cuda_kernel(run_error: &str) -> bool {
    CUDA_NO_KERNEL_ERRORS
        .iter()
        .any(|text| run_error.contains(text))
}

/// Linux on riscv64 only, so its module is absent everywhere else.
pub const SPACEMIT: PluginLibrary = PluginLibrary {
    name: "SpacemiTExecutionProvider",
    root_variable: "ORT_SPACEMIT_EP_ROOT",
    filename: "libonnxruntime_ep_spacemit.so",
    root_subdirectory: "lib",
};

/// Qualcomm's, on arm64 only. It lists the NPU, the graphics unit and the CPU as devices of one name.
pub const QNN: PluginLibrary = PluginLibrary {
    name: "QNNExecutionProvider",
    root_variable: "ORT_QNN_EP_ROOT",
    filename: if cfg!(windows) {
        "onnxruntime_providers_qnn.dll"
    } else {
        "libonnxruntime_providers_qnn.so"
    },
    root_subdirectory: if cfg!(windows) { "" } else { "lib" },
};

#[derive(Clone)]
pub struct PluginDevice<D> {
    pub provider: String,
    pub device: D,
}

/// The adapter must retain its owning environment throughout each call and validate every enumerated device.
pub trait RuntimeBinding {
    type Options;
    type Device;

    fn register_library(&self, name: &str, path: &Path) -> Result<(), String>;
    /// CUDA's cards sorted by their `cuda_device_id`: the plugin lists them in the system's order.
    fn devices(&self) -> Result<Vec<PluginDevice<Self::Device>>, String>;
    fn append_provider(
        &self,
        options: &mut Self::Options,
        device: &Self::Device,
        values: &[(&str, &str)],
    ) -> Result<(), String>;
}

fn canonical_module(candidate: &Path, advertised: bool) -> Result<Option<PathBuf>, String> {
    let path = match fs::canonicalize(candidate) {
        Ok(path) => path,
        Err(error) => {
            let absent = matches!(fs::symlink_metadata(candidate), Err(ref entry) if entry.kind() == ErrorKind::NotFound);
            if !advertised && error.kind() == ErrorKind::NotFound && absent {
                return Ok(None);
            }
            return Err(format!(
                "Cannot resolve plugin module {}: {error}",
                candidate.display()
            ));
        }
    };
    if !path.is_file() {
        return Err(format!(
            "Plugin module is not a regular file: {}",
            path.display()
        ));
    }
    Ok(Some(path))
}

/// An advertised image root wins; only an absent advertisement and bundled module permit no plugin.
pub fn plugin_library_path(
    plugin: &PluginLibrary,
    bundled: &Path,
    advertised: Option<&OsStr>,
) -> Result<Option<PathBuf>, String> {
    // A plugin without a root variable lies beside ONNX Runtime only.
    let advertised = advertised.filter(|_| !plugin.root_variable.is_empty());
    if let Some(root) = advertised.filter(|root| !root.is_empty()) {
        let root = Path::new(root);
        if !root.is_absolute() {
            return Err(format!(
                "{} must be an absolute directory: {}",
                plugin.root_variable,
                root.display()
            ));
        }
        if !root.is_dir() {
            return Err(format!(
                "{} is not a directory: {}",
                plugin.root_variable,
                root.display()
            ));
        }
        return canonical_module(
            &root.join(plugin.root_subdirectory).join(plugin.filename),
            true,
        );
    }
    if bundled.as_os_str().is_empty() {
        return Ok(None);
    }
    if !bundled.is_absolute() {
        return Err(format!(
            "Bundled ORT directory must be absolute: {}",
            bundled.display()
        ));
    }
    canonical_module(&bundled.join(plugin.filename), false)
}

struct ProviderRequest<'a> {
    plugin: &'a PluginLibrary,
    index: usize,
    bundled: &'a Path,
    advertised: Option<&'a OsStr>,
    values: &'a [(&'a str, &'a str)],
}

/// Share one registry for one environment; this cache does not coordinate external unregistration.
pub struct PluginRegistry<B> {
    binding: B,
    registered: Mutex<BTreeMap<&'static str, PathBuf>>,
}

impl<B: RuntimeBinding> PluginRegistry<B> {
    pub fn new(binding: B) -> Self {
        Self {
            binding,
            registered: Mutex::new(BTreeMap::new()),
        }
    }

    fn ensure_registered(
        &self,
        registered: &mut BTreeMap<&'static str, PathBuf>,
        plugin: &PluginLibrary,
        bundled: &Path,
        advertised: Option<&OsStr>,
        reuse_existing: bool,
    ) -> Result<(), String> {
        let path = plugin_library_path(plugin, bundled, advertised)?
            .ok_or_else(|| format!("{} plugin is unavailable", plugin.name))?;
        if let Some(previous) = registered.get(plugin.name) {
            if previous != &path {
                return Err(format!(
                    "{} is already registered from {}, refusing {}",
                    plugin.name,
                    previous.display(),
                    path.display()
                ));
            }
            return Ok(());
        }
        // Another library's registration is used, never recorded as this registry's own.
        if reuse_existing
            && self
                .binding
                .devices()?
                .iter()
                .any(|device| device.provider == plugin.name)
        {
            return Ok(());
        }
        match self.binding.register_library(plugin.name, &path) {
            // Registered by another library that lists no device: the caller's selection then says so.
            Err(error) if reuse_existing && error.contains(ALREADY_REGISTERED_ERROR) => {
                return Ok(())
            }
            outcome => outcome?,
        }
        registered.insert(plugin.name, path);
        Ok(())
    }

    pub fn append_provider(
        &self,
        options: &mut B::Options,
        plugin: &PluginLibrary,
        index: usize,
        bundled: &Path,
        advertised: Option<&OsStr>,
        values: &[(&str, &str)],
    ) -> Result<(), String> {
        let request = ProviderRequest {
            plugin,
            index,
            bundled,
            advertised,
            values,
        };
        self.append(options, &request, false)
    }

    /// Uses a device another library of the process already registered instead of registering the module again.
    pub fn append_provider_reusing_external(
        &self,
        options: &mut B::Options,
        plugin: &PluginLibrary,
        index: usize,
        bundled: &Path,
        advertised: Option<&OsStr>,
        values: &[(&str, &str)],
    ) -> Result<(), String> {
        let request = ProviderRequest {
            plugin,
            index,
            bundled,
            advertised,
            values,
        };
        self.append(options, &request, true)
    }

    fn append(
        &self,
        options: &mut B::Options,
        request: &ProviderRequest,
        reuse_existing: bool,
    ) -> Result<(), String> {
        let &ProviderRequest {
            plugin,
            index,
            bundled,
            advertised,
            values,
        } = request;
        let mut registered = self
            .registered
            .lock()
            .map_err(|_| "Plugin registry lock is poisoned".to_string())?;
        self.ensure_registered(&mut registered, plugin, bundled, advertised, reuse_existing)?;
        let devices: Vec<_> = self
            .binding
            .devices()?
            .into_iter()
            .filter(|device| device.provider == plugin.name)
            .collect();
        let selected = devices.get(index).ok_or_else(|| {
            format!(
                "{} device index {index} is unavailable; found {}",
                plugin.name,
                devices.len()
            )
        })?;
        self.binding
            .append_provider(options, &selected.device, values)
    }
}
