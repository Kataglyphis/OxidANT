//! One-time GStreamer runtime initialization.

use std::ffi::OsString;
use std::path::{Path, PathBuf};
use std::sync::OnceLock;

static GST_INIT: OnceLock<Result<(), String>> = OnceLock::new();

/// Initializes GStreamer exactly once, resolving the plugin directory first.
/// The only supported entry point: the plugin variables must be set before `gst::init()`.
pub fn ensure_gst_initialized() -> anyhow::Result<()> {
    let result = GST_INIT.get_or_init(|| {
        // Other threads run by now. glibc's getenv bears a setenv beside it since 2.41, and no package starts on an older one.
        if let Some(dir) = bundled_plugin_dir() {
            if std::env::var_os("GST_PLUGIN_PATH").is_none() {
                log::info!(
                    "GST_PLUGIN_PATH not set, using the bundled {}",
                    dir.display()
                );
            }
            for (name, value) in missing_bundle_env(&dir, cache_root().as_deref(), |name| {
                std::env::var_os(name).is_some()
            }) {
                std::env::set_var(name, value);
            }
        } else if std::env::var_os("GST_PLUGIN_PATH").is_none() {
            if let Some(dir) = image_plugin_dir() {
                log::info!("GST_PLUGIN_PATH not set, using {}", dir.display());
                std::env::set_var("GST_PLUGIN_PATH", &dir);
            }
        }
        gstreamer::init().map_err(|e| e.to_string())
    });
    result
        .clone()
        .map_err(|e| anyhow::anyhow!("GStreamer init failed: {e}"))
}

/// The container/dev-image prefix, the fallback when nothing is bundled.
fn image_plugin_dir() -> Option<PathBuf> {
    #[cfg(windows)]
    let image = PathBuf::from(r"C:\runtime\lib\gstreamer-1.0");
    #[cfg(not(windows))]
    let image = PathBuf::from("/usr/lib/gstreamer-1.0");

    image.is_dir().then_some(image)
}

/// The plugin dir a packaged app carries beside its exe: `gstreamer-1.0` or `lib/gstreamer-1.0`.
pub fn bundled_plugin_dir() -> Option<PathBuf> {
    let exe = std::env::current_exe().ok()?;
    let dir = exe.parent()?;
    [
        dir.join("gstreamer-1.0"),
        dir.join("lib").join("gstreamer-1.0"),
    ]
    .into_iter()
    .find(|p| p.is_dir())
}

/// What makes GStreamer load the package's plugins and nothing else (ANTfrastructure's linux-build-basics.md).
fn bundled_env(plugin_dir: &Path, cache_root: Option<&Path>) -> Vec<(&'static str, OsString)> {
    let mut env = vec![
        ("GST_PLUGIN_PATH", plugin_dir.as_os_str().to_owned()),
        // Unset, GStreamer adds the host's plugin directories, which are built against another GStreamer.
        ("GST_PLUGIN_SYSTEM_PATH", OsString::new()),
        ("GST_PLUGIN_SYSTEM_PATH_1_0", OsString::new()),
        // Without a gst-plugin-scanner the scan must run in-process.
        ("GST_REGISTRY_FORK", OsString::from("no")),
    ];
    // One registry per installed copy: a copy never reads what another GStreamer wrote.
    if let Some(root) = cache_root {
        let name = format!("gstreamer-{:016x}.bin", fnv1a(plugin_dir));
        env.push((
            "GST_REGISTRY",
            root.join("kataglyphis").join(name).into_os_string(),
        ));
    }
    env
}

/// Preserve each caller-supplied setting while providing every other bundle default.
fn missing_bundle_env(
    plugin_dir: &Path,
    cache_root: Option<&Path>,
    is_set: impl Fn(&str) -> bool,
) -> Vec<(&'static str, OsString)> {
    // An in-process scan can register webrtcsink before the encoders its codec list needs.
    let scanner = is_set("GST_PLUGIN_SCANNER") || is_set("GST_PLUGIN_SCANNER_1_0");
    bundled_env(plugin_dir, cache_root)
        .into_iter()
        .filter(|(name, _)| !is_set(name) && !(scanner && *name == "GST_REGISTRY_FORK"))
        .collect()
}

/// The user's cache directory: `%LOCALAPPDATA%`, else `$XDG_CACHE_HOME`, else `~/.cache`.
fn cache_root() -> Option<PathBuf> {
    let non_empty = |name: &str| std::env::var_os(name).filter(|v| !v.is_empty());
    if cfg!(windows) {
        return non_empty("LOCALAPPDATA").map(PathBuf::from);
    }
    non_empty("XDG_CACHE_HOME")
        .map(PathBuf::from)
        .or_else(|| non_empty("HOME").map(|home| PathBuf::from(home).join(".cache")))
}

/// FNV-1a over the path's bytes: stable across runs and builds, unlike `DefaultHasher`.
fn fnv1a(path: &Path) -> u64 {
    path.as_os_str()
        .as_encoded_bytes()
        .iter()
        .fold(0xcbf2_9ce4_8422_2325, |hash, byte| {
            (hash ^ u64::from(*byte)).wrapping_mul(0x0100_0000_01b3)
        })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[cfg(target_os = "linux")]
    fn inherit_qemu_env(
        child: &mut std::process::Command,
        lookup: impl Fn(&str) -> Option<OsString>,
    ) {
        for name in ["QEMU_LD_PREFIX", "QEMU_CPU"] {
            if let Some(value) = lookup(name) {
                child.env(name, value);
            }
        }
    }

    fn value<'a>(env: &'a [(&str, OsString)], name: &str) -> Option<&'a OsString> {
        env.iter().find(|(n, _)| *n == name).map(|(_, v)| v)
    }

    #[test]
    fn a_bundle_loads_its_own_plugins_and_no_host_ones() {
        let dir = Path::new("/opt/oxidant/lib/gstreamer-1.0");
        let env = bundled_env(dir, Some(Path::new("/home/u/.cache")));
        assert_eq!(
            value(&env, "GST_PLUGIN_PATH"),
            Some(&dir.as_os_str().to_owned())
        );
        assert_eq!(
            value(&env, "GST_PLUGIN_SYSTEM_PATH"),
            Some(&OsString::new())
        );
        assert_eq!(
            value(&env, "GST_PLUGIN_SYSTEM_PATH_1_0"),
            Some(&OsString::new())
        );
        assert_eq!(
            value(&env, "GST_REGISTRY_FORK"),
            Some(&OsString::from("no"))
        );
    }

    // bundled_env scans in process, which on a fresh registry can leave webrtcsink without codecs.
    #[test]
    fn a_package_without_a_scanner_carries_no_webrtcsink() {
        for (file, list) in [
            (
                "package-linux.sh",
                include_str!("../../../scripts/linux/package-linux.sh"),
            ),
            (
                "Build-Windows.config.psd1",
                include_str!("../../../scripts/windows/Build-Windows.config.psd1"),
            ),
        ] {
            assert!(list.contains("videotestsrc"), "{file}: no plugin list");
            assert!(!list.contains("rswebrtc"), "{file}");
        }
    }

    #[test]
    fn a_caller_scanner_keeps_the_scan_out_of_process() {
        let dir = Path::new("/opt/app/lib/gstreamer-1.0");
        for scanner in ["GST_PLUGIN_SCANNER", "GST_PLUGIN_SCANNER_1_0"] {
            let env = missing_bundle_env(dir, None, |name| {
                name == "GST_PLUGIN_PATH" || name == scanner
            });
            assert_eq!(value(&env, "GST_REGISTRY_FORK"), None, "{scanner}");
            assert_eq!(
                value(&env, "GST_PLUGIN_SYSTEM_PATH"),
                Some(&OsString::new())
            );
            assert_eq!(value(&env, "GST_PLUGIN_PATH"), None);
        }
        let without = missing_bundle_env(dir, None, |name| name == "GST_PLUGIN_PATH");
        assert_eq!(
            value(&without, "GST_REGISTRY_FORK"),
            Some(&OsString::from("no"))
        );
    }

    #[cfg(target_os = "linux")]
    #[test]
    fn qemu_child_keeps_only_the_emulator_settings() {
        let mut child = std::process::Command::new("/bin/sh");
        child.args([
            "-c",
            "test \"$QEMU_LD_PREFIX\" = /target/sysroot && test \"$QEMU_CPU\" = rva23u64",
        ]);
        child.env_clear();
        inherit_qemu_env(&mut child, |name| match name {
            "QEMU_LD_PREFIX" => Some(OsString::from("/target/sysroot")),
            "QEMU_CPU" => Some(OsString::from("rva23u64")),
            _ => panic!("unexpected inherited variable: {name}"),
        });
        let env: Vec<_> = child.get_envs().collect();
        assert_eq!(env.len(), 2);
        assert!(env.iter().any(|(key, value)| {
            *key == "QEMU_LD_PREFIX" && *value == Some(std::ffi::OsStr::new("/target/sysroot"))
        }));
        assert!(env.iter().any(|(key, value)| {
            *key == "QEMU_CPU" && *value == Some(std::ffi::OsStr::new("rva23u64"))
        }));
        assert!(child.status().unwrap().success());

        let mut unset = std::process::Command::new("/bin/sh");
        unset.env_clear();
        inherit_qemu_env(&mut unset, |_| None);
        assert_eq!(unset.get_envs().count(), 0);
    }

    #[cfg(target_os = "linux")]
    #[test]
    fn caller_plugin_path_keeps_other_bundle_defaults() {
        const CHILD: &str = "OXIDANT_TEST_BUNDLED_GSTREAMER_CHILD";
        if let Some(mode) = std::env::var_os(CHILD) {
            ensure_gst_initialized().unwrap();
            let plugins = if mode == "empty" {
                ""
            } else {
                "/caller/plugins"
            };
            assert_eq!(std::env::var("GST_PLUGIN_PATH").unwrap(), plugins);
            assert_eq!(std::env::var("GST_PLUGIN_SYSTEM_PATH").unwrap(), "");
            let expected = if mode == "explicit" {
                "/caller/system"
            } else {
                ""
            };
            assert_eq!(
                std::env::var("GST_PLUGIN_SYSTEM_PATH_1_0").unwrap(),
                expected
            );
            assert_eq!(std::env::var("GST_REGISTRY_FORK").unwrap(), "no");
            assert!(std::env::var_os("GST_REGISTRY").is_some());
            return;
        }

        let stamp = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let dir = std::env::temp_dir().join(format!("oxidant-gst-{}-{stamp}", std::process::id()));
        std::fs::create_dir_all(dir.join("lib/gstreamer-1.0")).unwrap();
        let executable = dir.join("media-test");
        // By a process of its own: a file open for writing here leaks into another test's child, and then cannot run.
        let copied = std::process::Command::new("cp")
            .arg(std::env::current_exe().unwrap())
            .arg(&executable)
            .status();
        assert!(copied.unwrap().success());
        for mode in ["default", "explicit", "empty"] {
            let mut child = std::process::Command::new(&executable);
            child
                .args([
                    "--exact",
                    "runtime::tests::caller_plugin_path_keeps_other_bundle_defaults",
                ])
                .env_clear()
                .env(CHILD, mode)
                .env("HOME", &dir)
                .env("XDG_CACHE_HOME", &dir)
                .env("PATH", "/usr/bin:/bin")
                .env(
                    "GST_PLUGIN_PATH",
                    if mode == "empty" {
                        ""
                    } else {
                        "/caller/plugins"
                    },
                )
                .env(
                    "LD_LIBRARY_PATH",
                    std::env::var_os("LD_LIBRARY_PATH").unwrap_or_default(),
                );
            inherit_qemu_env(&mut child, |name| std::env::var_os(name));
            if mode == "explicit" {
                child.env("GST_PLUGIN_SYSTEM_PATH_1_0", "/caller/system");
            }
            let output = child.output().unwrap();
            if !output.status.success() {
                let _ = std::fs::remove_dir_all(&dir);
                panic!(
                    "{mode} child failed: {} {}",
                    String::from_utf8_lossy(&output.stdout),
                    String::from_utf8_lossy(&output.stderr)
                );
            }
        }
        std::fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn each_installed_copy_keeps_its_own_registry() {
        let cache = Path::new("/home/u/.cache");
        let registry = |dir: &str| {
            value(&bundled_env(Path::new(dir), Some(cache)), "GST_REGISTRY")
                .cloned()
                .map(PathBuf::from)
                .unwrap()
        };
        let a = registry("/opt/oxidant/lib/gstreamer-1.0");
        assert!(a.starts_with(cache.join("kataglyphis")), "{a:?}");
        assert_eq!(a, registry("/opt/oxidant/lib/gstreamer-1.0"));
        assert_ne!(a, registry("/tmp/oxidant/lib/gstreamer-1.0"));
    }

    #[test]
    fn without_a_cache_dir_gstreamer_keeps_its_default_registry() {
        let env = bundled_env(Path::new("/b/lib/gstreamer-1.0"), None);
        assert_eq!(value(&env, "GST_REGISTRY"), None);
        assert_eq!(env.len(), 4);
    }

    #[test]
    fn the_registry_hash_is_fnv1a() {
        // The published FNV-1a 64 vectors: the empty input and "a".
        assert_eq!(fnv1a(Path::new("")), 0xcbf2_9ce4_8422_2325);
        assert_eq!(fnv1a(Path::new("a")), 0xaf63_dc4c_8601_ec8c);
    }
}
