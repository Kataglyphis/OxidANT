use std::path::Path;

use anyhow::{bail, Context, Result};

pub(crate) fn validate_model_path(model_path: &str) -> Result<std::path::PathBuf> {
    let path = Path::new(model_path);
    let canonical = path
        .canonicalize()
        .with_context(|| format!("Model path does not exist or is inaccessible: '{model_path}'"))?;
    if !canonical.is_file() {
        bail!("Model path is not a file: '{}'", canonical.display());
    }
    let ext = canonical.extension().and_then(|s| s.to_str()).unwrap_or("");
    if ext != "onnx" {
        bail!(
            "Model file should have .onnx extension, got '{}': {}",
            ext,
            canonical.display()
        );
    }
    Ok(canonical)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_directory_is_refused_as_not_a_file() {
        let dir = std::env::temp_dir();
        let error = validate_model_path(dir.to_str().unwrap()).unwrap_err();
        assert!(format!("{error:#}").contains("is not a file"), "{error:#}");
    }

    #[test]
    fn a_file_without_the_onnx_extension_is_refused() {
        let path = std::env::temp_dir().join(format!("oxidant-model-{}.txt", std::process::id()));
        std::fs::write(&path, b"onnx").unwrap();
        let result = validate_model_path(path.to_str().unwrap());
        std::fs::remove_file(&path).unwrap();
        let error = result.unwrap_err();
        assert!(
            format!("{error:#}").contains("should have .onnx extension, got 'txt'"),
            "{error:#}"
        );
    }
}
