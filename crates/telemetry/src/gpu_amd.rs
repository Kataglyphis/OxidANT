//! The load and memory files amdgpu keeps for its card: https://docs.kernel.org/gpu/amdgpu/thermal.html

use std::fs;
use std::path::{Path, PathBuf};

use crate::gpu::GpuSample;

const LOAD: &str = "gpu_busy_percent";

/// The device folder of the first card below `drm` whose driver tells its load.
pub(crate) fn first_card(drm: &Path) -> Option<PathBuf> {
    fs::read_dir(drm)
        .ok()?
        .flatten()
        .map(|card| card.path().join("device"))
        .filter(|device| device.join(LOAD).is_file())
        .min()
}

pub(crate) fn sample(device: &Path) -> Option<GpuSample> {
    let read = |file: &str| -> Option<u64> {
        fs::read_to_string(device.join(file))
            .ok()?
            .trim()
            .parse()
            .ok()
    };
    let sample = GpuSample {
        utilization_pct: read(LOAD).map(|percent| percent as f64),
        dedicated_used_bytes: read("mem_info_vram_used"),
        shared_used_bytes: read("mem_info_gtt_used"),
        total_committed_bytes: None,
    };
    (sample != GpuSample::default()).then_some(sample)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn card(drm: &Path, name: &str, files: &[(&str, &str)]) -> PathBuf {
        let device = drm.join(name).join("device");
        fs::create_dir_all(&device).unwrap();
        for (file, text) in files {
            fs::write(device.join(file), text).unwrap();
        }
        device
    }

    #[test]
    fn the_first_card_that_tells_its_load_is_read() {
        let drm = tempfile::tempdir().unwrap();
        card(drm.path(), "card0", &[("vendor", "0x8086\n")]);
        let amd = card(
            drm.path(),
            "card1",
            &[
                (LOAD, "37\n"),
                ("mem_info_vram_used", "1073741824\n"),
                ("mem_info_gtt_used", "4096\n"),
            ],
        );
        card(drm.path(), "renderD129", &[(LOAD, "37\n")]);

        assert_eq!(first_card(drm.path()).as_ref(), Some(&amd));
        assert_eq!(
            sample(&amd),
            Some(GpuSample {
                utilization_pct: Some(37.0),
                dedicated_used_bytes: Some(1 << 30),
                shared_used_bytes: Some(4096),
                total_committed_bytes: None,
            })
        );
    }

    #[test]
    fn without_such_a_card_or_without_readable_files_there_is_nothing() {
        let drm = tempfile::tempdir().unwrap();
        assert_eq!(first_card(drm.path()), None);
        assert_eq!(first_card(&drm.path().join("absent")), None);
        let asleep = card(drm.path(), "card0", &[(LOAD, "")]);
        assert_eq!(sample(&asleep), None);
    }
}
