use super::*;

#[path = "../../tests/common/onnx.rs"]
mod onnx;

use onnx::{bytes, file, node, value, FLOAT};

#[test]
fn only_the_providers_that_need_it_run_one_by_one() {
    for device in [Device::Directml(None), Device::Migraphx(Some(0))] {
        assert!(runs_one_by_one(device), "{device:?}");
    }
    for device in [Device::Cpu, Device::Cuda(Some(0)), Device::Xnnpack] {
        assert!(!runs_one_by_one(device), "{device:?}");
    }
}

#[test]
fn a_compiled_model_is_kept_whole_and_made_anew_when_it_does_not_load() {
    let folder = std::env::temp_dir().join(format!("kataglyphis-kept-{}", std::process::id()));
    std::fs::create_dir_all(&folder).unwrap();
    let kept = folder.join("model.onnx");
    let files = || std::fs::read_dir(&folder).unwrap().count();
    // Reads what it finds, and says "compiled" when it had to write it.
    let load = |source: Source| match source {
        Source::Compiled(file) => match std::fs::read_to_string(file)?.as_str() {
            "good" => Ok("kept"),
            other => anyhow::bail!("{other} does not load"),
        },
        Source::ModelInto(file) => {
            assert_ne!(file, kept, "half a file must not have the name");
            std::fs::write(file, "good")?;
            Ok("compiled")
        }
        Source::Model => unreachable!(),
    };
    assert_eq!(kept_or_compiled(&kept, load).unwrap(), "compiled");
    assert_eq!(kept_or_compiled(&kept, load).unwrap(), "kept");
    std::fs::write(&kept, "damaged").unwrap();
    assert_eq!(kept_or_compiled(&kept, load).unwrap(), "compiled");
    assert_eq!(std::fs::read_to_string(&kept).unwrap(), "good");
    std::fs::remove_file(&kept).unwrap();
    let failed: anyhow::Result<()> = kept_or_compiled(&kept, |source| {
        if let Source::ModelInto(file) = source {
            std::fs::write(file, "half")?;
        }
        anyhow::bail!("no NPU")
    });
    assert_eq!(failed.unwrap_err().to_string(), "no NPU");
    assert_eq!(files(), 0, "a failed load leaves nothing behind");
    std::fs::remove_dir_all(folder).unwrap();
}

#[test]
fn spacemits_workers_replace_ort_s_own_pool() {
    assert_eq!(
        intra_op_pool(Some("SpacemiTExecutionProvider"), true, 7),
        (false, 1)
    );
    assert_eq!(
        intra_op_pool(Some("CUDAExecutionProvider"), true, 7),
        (true, 7)
    );
    assert_eq!(intra_op_pool(None, false, 3), (false, 3));
}

/// Says it keeps a compiled model, but ONNX Runtime's CPU code runs it and compiles none.
struct KeepsNone(std::path::PathBuf);

impl Provider for KeepsNone {
    fn name(&self) -> &'static str {
        "KeepsNoneExecutionProvider"
    }

    fn is_available(&self) -> ort::Result<bool> {
        Ok(true)
    }

    fn register(&self, _: &mut SessionBuilder) -> ort::Result<()> {
        Ok(())
    }

    fn compiled_model(&self, _: &Path) -> Option<std::path::PathBuf> {
        Some(self.0.clone())
    }
}

#[test]
fn a_compiled_model_that_cannot_be_kept_costs_no_session() {
    let folder = std::env::temp_dir().join(format!("kataglyphis-none-{}", std::process::id()));
    std::fs::create_dir_all(&folder).unwrap();
    let graph = [
        bytes(1, &node("Relu", &["images"], &["positive"], &[])),
        bytes(2, b"relu"),
        bytes(11, &value("images", FLOAT, &[1, 2])),
        bytes(12, &value("positive", FLOAT, &[1, 2])),
    ]
    .concat();
    let model = folder.join("relu.onnx");
    std::fs::write(&model, file(&graph, &[])).unwrap();
    crate::ort_runtime::ensure_ort_loaded().unwrap();
    let provider = KeepsNone(folder.join("kept.onnx"));
    let settings = Settings {
        intra_threads: 1,
        inter_threads: Some(1),
        spin: false,
        parallel: false,
        memory_pattern: true,
        profile: None,
    };
    let session = create_session(&model, Some(&provider), None, &settings).unwrap();
    assert_eq!(names(session.outputs()), ["positive"]);
    assert!(!provider.0.exists());
    drop(session);
    std::fs::remove_dir_all(folder).unwrap();
}
