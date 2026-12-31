//! Where the chain-built ONNX Runtime dylib is: `ORT_DYLIB_PATH`, exe dir, chain prefix; shared by `ort` and GenAI.
//! No bare-name fallback: Windows would find System32's in-box `onnxruntime.dll` first.

use std::ffi::OsString;
use std::path::{Path, PathBuf};
use std::sync::OnceLock;

#[cfg(windows)]
pub const DYLIB_NAMES: &[&str] = &["onnxruntime.dll"];
#[cfg(not(windows))]
pub const DYLIB_NAMES: &[&str] = &["libonnxruntime.so", "libonnxruntime.so.1"];

/// The chain prefix baked into the family images when no variable names it.
#[cfg(windows)]
const IMAGE_CHAIN_DIR: &str = r"C:\runtime\lib\onnxruntime-source\bin";
#[cfg(not(windows))]
const IMAGE_CHAIN_DIR: &str = "/usr/local/lib/onnxruntime-cpu/lib";

/// The chain's ORT source dir as ORT embeds it through `__FILE__`; must match the hub's build.
#[cfg(windows)]
pub const CHAIN_SOURCE_MARKER: Option<&str> = Some(r"C:\temp\onnx-src\onnxruntime\core\");
#[cfg(target_os = "linux")]
pub const CHAIN_SOURCE_MARKER: Option<&str> = Some("/opt/onnxruntime/onnxruntime/core/");
/// The family builds ORT for no other target, so nothing may be loaded there.
/// The hub's Android ORT checkout (`build-android.sh`), which the image's `$ONNXRUNTIME_ROOT_ANDROID` comes from.
#[cfg(target_os = "android")]
pub const CHAIN_SOURCE_MARKER: Option<&str> = Some("/opt/onnxruntime-android/onnxruntime/core/");
#[cfg(not(any(windows, target_os = "linux", target_os = "android")))]
pub const CHAIN_SOURCE_MARKER: Option<&str> = None;

use crate::provenance::embeds_marker;

/// Refuses `path` unless it was compiled from the chain's ORT checkout.
pub fn verify_chain_build(path: &Path) -> Result<(), String> {
    let Some(marker) = CHAIN_SOURCE_MARKER else {
        return Err(format!(
            "no chain-built ONNX Runtime exists for this target; refusing {}",
            path.display()
        ));
    };
    let bytes = std::fs::read(path).map_err(|e| format!("cannot read {}: {e}", path.display()))?;
    if !embeds_marker(&bytes, marker) {
        return Err(format!(
            "{} is not the family's chain-built ONNX Runtime: it does not embed the chain source path '{marker}'. A downloaded, pip, distro or OS copy is refused.",
            path.display()
        ));
    }
    Ok(())
}

/// Everything the search reads from the process, so the ordering is testable.
#[derive(Debug, Default, Clone)]
pub struct DylibSearch {
    /// `ORT_DYLIB_PATH`, when set and non-empty.
    pub explicit: Option<OsString>,
    /// Directory of the running executable.
    pub exe_dir: Option<PathBuf>,
    /// Chain directories named by the environment, highest priority first.
    pub chain_dirs: Vec<PathBuf>,
}

impl DylibSearch {
    /// Reads `ORT_DYLIB_PATH`, the exe dir and `ONNX_ROOT` (Windows) or `ORT_LIB_LOCATION`.
    pub fn from_process() -> Self {
        let explicit = std::env::var_os("ORT_DYLIB_PATH").filter(|v| !v.is_empty());
        let exe_dir = std::env::current_exe()
            .ok()
            .and_then(|exe| exe.parent().map(Path::to_path_buf));
        let mut chain_dirs = Vec::new();
        #[cfg(windows)]
        if let Some(root) = std::env::var_os("ONNX_ROOT").filter(|v| !v.is_empty()) {
            chain_dirs.push(PathBuf::from(root).join("bin"));
        }
        #[cfg(not(windows))]
        if let Some(dir) = std::env::var_os("ORT_LIB_LOCATION").filter(|v| !v.is_empty()) {
            chain_dirs.push(PathBuf::from(dir));
        }
        // The app runs from app_process, so the APK's extracted libraries sit beside this module, not the executable.
        #[cfg(target_os = "android")]
        chain_dirs.extend(module_dir());
        chain_dirs.push(PathBuf::from(IMAGE_CHAIN_DIR));
        Self {
            explicit,
            exe_dir,
            chain_dirs,
        }
    }

    /// Candidates in priority order; an explicit path is the only one, so a typo fails loudly.
    pub fn candidates(&self) -> Vec<PathBuf> {
        if let Some(explicit) = &self.explicit {
            let path = PathBuf::from(explicit);
            // `has_root` too: on Windows "/x" is not absolute, yet not exe-relative.
            if !path.is_absolute() && !path.has_root() {
                if let Some(dir) = &self.exe_dir {
                    return vec![dir.join(&path), path];
                }
            }
            return vec![path];
        }
        let mut dirs: Vec<PathBuf> = Vec::new();
        if let Some(dir) = &self.exe_dir {
            dirs.push(dir.clone());
            // The Flutter Linux bundle keeps its libraries in <bundle>/lib.
            #[cfg(not(windows))]
            dirs.push(dir.join("lib"));
        }
        dirs.extend(self.chain_dirs.iter().cloned());
        dirs.iter()
            .flat_map(|dir| DYLIB_NAMES.iter().map(move |name| dir.join(name)))
            .collect()
    }

    /// The first existing candidate, made absolute, or an error naming every path tried.
    pub fn resolve(&self, exists: impl Fn(&Path) -> bool) -> Result<PathBuf, String> {
        let candidates = self.candidates();
        if let Some(found) = candidates.iter().find(|p| exists(p)) {
            // The OS loader would search for a relative path, not open the file just checked.
            return std::path::absolute(found)
                .map_err(|e| format!("cannot make {} absolute: {e}", found.display()));
        }
        let tried: Vec<String> = candidates.iter().map(|p| p.display().to_string()).collect();
        if self.explicit.is_some() {
            return Err(format!(
                "ORT_DYLIB_PATH names no file (tried: {}). Point it at the family's chain-built ONNX Runtime.",
                tried.join(", ")
            ));
        }
        Err(format!(
            "No chain-built ONNX Runtime found (tried: {}). Stage it next to the executable or set ORT_DYLIB_PATH; a bare-name load is refused because it would reach the OS copy in System32.",
            tried.join(", ")
        ))
    }
}

/// The directory of the shared object that holds this code: on Android, the APK's extracted native-library directory.
#[cfg(target_os = "android")]
fn module_dir() -> Option<PathBuf> {
    use std::ffi::{c_char, c_int, c_void, CStr, OsStr};
    use std::os::unix::ffi::OsStrExt;
    #[repr(C)]
    struct DlInfo {
        fname: *const c_char,
        fbase: *mut c_void,
        sname: *const c_char,
        saddr: *mut c_void,
    }
    unsafe extern "C" {
        fn dladdr(address: *const c_void, info: *mut DlInfo) -> c_int;
    }
    let mut info = DlInfo {
        fname: std::ptr::null(),
        fbase: std::ptr::null_mut(),
        sname: std::ptr::null(),
        saddr: std::ptr::null_mut(),
    };
    let address = module_dir as fn() -> Option<PathBuf> as *const c_void;
    // SAFETY: dladdr only fills `info` for an address of this loaded module.
    if unsafe { dladdr(address, &mut info) } == 0 || info.fname.is_null() {
        return None;
    }
    // SAFETY: a non-null dli_fname is a NUL-terminated path that lives as long as the module, which holds this code.
    let name = unsafe { CStr::from_ptr(info.fname) };
    Path::new(OsStr::from_bytes(name.to_bytes()))
        .parent()
        .map(Path::to_path_buf)
}

/// The ONNX Runtime the program links itself, which the system's loader has opened already.
static LINKED: OnceLock<PathBuf> = OnceLock::new();

/// Names the ONNX Runtime a host links, before anything loads one: it goes before every place of the search, since two of
/// them in one process would share no environment. The first name stays; whether this one is it comes back.
pub fn host_links(path: &Path) -> bool {
    LINKED.get_or_init(|| path.to_path_buf()) == path
}

/// Whether a host named the ONNX Runtime it links, so nothing was searched.
pub fn is_host_linked() -> bool {
    LINKED.get().is_some()
}

fn linked_or_found(linked: Option<&Path>, search: &DylibSearch) -> Result<PathBuf, String> {
    match linked {
        Some(path) => Ok(path.to_path_buf()),
        None => search.resolve(Path::is_file),
    }
}

/// The verified chain ORT this process may load, from the same search `ort` uses.
pub fn chain_ort_path() -> Result<PathBuf, String> {
    let linked = LINKED.get().map(PathBuf::as_path);
    let path = linked_or_found(linked, &DylibSearch::from_process())?;
    verify_chain_build(&path)?;
    Ok(path)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::provenance::embeds_marker;

    fn search(explicit: Option<&str>, exe_dir: Option<&str>, chain: &[&str]) -> DylibSearch {
        DylibSearch {
            explicit: explicit.map(OsString::from),
            exe_dir: exe_dir.map(PathBuf::from),
            chain_dirs: chain.iter().map(PathBuf::from).collect(),
        }
    }

    #[test]
    fn exe_dir_wins_over_the_chain_prefix() {
        let s = search(None, Some("/app"), &["/chain"]);
        let first = s.candidates().into_iter().next().unwrap();
        assert!(first.starts_with("/app"), "{first:?}");
    }

    #[cfg(not(windows))]
    #[test]
    fn a_bundle_s_lib_folder_wins_over_the_chain_prefix() {
        let s = search(None, Some("/app"), &["/chain"]);
        let found = s.resolve(|p| !p.starts_with("/app") || p.starts_with("/app/lib"));
        assert_eq!(found.unwrap(), Path::new("/app/lib").join(DYLIB_NAMES[0]));
    }

    #[test]
    fn never_offers_a_bare_name() {
        let s = search(None, Some("/app"), &["/chain"]);
        for candidate in s.candidates() {
            assert!(
                candidate
                    .parent()
                    .is_some_and(|p| !p.as_os_str().is_empty()),
                "{candidate:?}"
            );
        }
    }

    #[test]
    fn an_explicit_path_is_the_only_candidate() {
        let s = search(
            Some("/opt/ort/libonnxruntime.so"),
            Some("/app"),
            &["/chain"],
        );
        assert_eq!(
            s.candidates(),
            vec![PathBuf::from("/opt/ort/libonnxruntime.so")]
        );
    }

    #[test]
    fn a_missing_explicit_path_fails_instead_of_falling_through() {
        let s = search(Some("/nowhere/onnxruntime"), Some("/app"), &["/chain"]);
        let err = s.resolve(|_| false).unwrap_err().to_string();
        assert!(err.contains("ORT_DYLIB_PATH"), "{err}");
    }

    #[test]
    fn nothing_found_is_an_error_not_a_bare_load() {
        let s = search(None, Some("/app"), &["/chain"]);
        let err = s.resolve(|_| false).unwrap_err().to_string();
        assert!(err.contains("bare-name load is refused"), "{err}");
    }

    #[test]
    fn falls_back_to_the_chain_prefix() {
        let s = search(None, Some("/app"), &["/chain"]);
        let found = s.resolve(|p| p.starts_with("/chain")).unwrap();
        let chain = std::path::absolute("/chain").unwrap();
        assert!(found.starts_with(&chain), "{found:?}");
    }

    #[test]
    fn a_host_s_own_library_goes_before_the_search() {
        let search = search(Some("/nowhere/onnxruntime"), Some("/app"), &["/chain"]);
        let linked = Path::new("/wheel/libonnxruntime.so.1");
        assert_eq!(linked_or_found(Some(linked), &search).unwrap(), linked);
        assert!(linked_or_found(None, &search).is_err());
    }

    #[test]
    fn an_explicit_bare_name_resolves_to_an_absolute_path() {
        // Only the working directory holds it: ort would hand the bare name to the OS search.
        let s = search(Some(DYLIB_NAMES[0]), Some("/app"), &["/chain"]);
        let found = s.resolve(|p| p == Path::new(DYLIB_NAMES[0])).unwrap();
        assert!(found.is_absolute(), "{found:?}");
        assert!(
            found.parent().is_some_and(|p| !p.as_os_str().is_empty()),
            "{found:?}"
        );
    }

    #[test]
    fn the_chain_marker_matches_regardless_of_case() {
        let bin = b"\0ORT C:\\TEMP\\onnx-src\\onnxruntime\\core\\session\\x.cc\0";
        assert!(embeds_marker(bin, r"C:\temp\onnx-src\onnxruntime\core\"));
    }

    #[test]
    fn the_chain_marker_matches_forward_and_mixed_separators() {
        let forward = b"\0C:/temp/onnx-src/onnxruntime/core/mlas/lib/q4_dq.cpp\0";
        assert!(embeds_marker(
            forward,
            r"C:\temp\onnx-src\onnxruntime\core\"
        ));
        let mixed = b"\0C:/temp/onnx-src/onnxruntime\\core/framework/copy.h\0";
        assert!(embeds_marker(mixed, r"C:\temp\onnx-src\onnxruntime\core\"));
        let other_root = b"\0C:/temp/onnx-src2/onnxruntime/core/x.cc\0";
        assert!(!embeds_marker(
            other_root,
            r"C:\temp\onnx-src\onnxruntime\core\"
        ));
    }

    #[test]
    fn foreign_build_paths_are_not_the_chain() {
        // Windows ML's System32 copy and a manylinux (PyPI/GitHub release) build.
        let win = b"C:\\__w\\1\\s\\onnxruntime\\onnxruntime\\core\\session\\x.cc";
        assert!(!embeds_marker(win, r"C:\temp\onnx-src\onnxruntime\core\"));
        let linux = b"/onnxruntime_src/onnxruntime/core/session/x.cc";
        assert!(!embeds_marker(linux, "/opt/onnxruntime/onnxruntime/core/"));
    }

    fn scratch_file(name: &str, contents: &[u8]) -> PathBuf {
        let path = std::env::temp_dir().join(format!("ort-runtime-{}-{name}", std::process::id()));
        std::fs::write(&path, contents).unwrap();
        path
    }

    #[test]
    fn verify_refuses_a_dylib_without_the_chain_path() {
        let path = scratch_file(
            "foreign",
            b"C:\\__w\\1\\s\\onnxruntime\\onnxruntime\\core\\",
        );
        let result = verify_chain_build(&path);
        std::fs::remove_file(&path).unwrap();
        assert!(result.is_err());
    }

    #[cfg(any(windows, target_os = "linux"))]
    #[test]
    fn verify_accepts_a_dylib_with_the_chain_path() {
        let marker = CHAIN_SOURCE_MARKER.unwrap();
        let path = scratch_file("chain", format!("\0{marker}session\0").as_bytes());
        let result = verify_chain_build(&path);
        std::fs::remove_file(&path).unwrap();
        result.unwrap();
    }
}
