//! The status bar's load lines both editors show: a load in flight, and a load that failed.

/// Where a load is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LoadStage {
    Fetching,
    Parsing,
    Uploading,
}

/// `Loading Colosseum  ·  42 %`, or the stage when nothing is counted; `fraction` is done over all.
pub fn progress_text(name: &str, stage: LoadStage, fraction: Option<f32>) -> String {
    let detail = match (stage, fraction) {
        (LoadStage::Fetching, Some(fraction)) => {
            format!("{:.0} %", (fraction * 100.0).clamp(0.0, 100.0))
        }
        (LoadStage::Fetching, None) => "downloading".to_owned(),
        (LoadStage::Parsing, _) => "parsing".to_owned(),
        (LoadStage::Uploading, _) => "uploading".to_owned(),
    };
    format!("Loading {name}  ·  {detail}")
}

/// The error notice a failed load leaves until the next one starts; the scene before it stays.
pub fn failed_text(name: &str, error: &str) -> String {
    format!("Could not load {name}: {error}")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn progress_names_the_scene_and_its_stage() {
        assert_eq!(
            progress_text("Colosseum", LoadStage::Fetching, Some(0.424)),
            "Loading Colosseum  ·  42 %"
        );
        assert_eq!(
            progress_text("Colosseum", LoadStage::Fetching, Some(1.7)),
            "Loading Colosseum  ·  100 %",
            "a compressed body overshoots"
        );
        assert_eq!(
            progress_text("Colosseum", LoadStage::Fetching, None),
            "Loading Colosseum  ·  downloading"
        );
        assert_eq!(
            progress_text("Colosseum", LoadStage::Parsing, Some(0.5)),
            "Loading Colosseum  ·  parsing"
        );
        assert_eq!(
            progress_text("card", LoadStage::Uploading, None),
            "Loading card  ·  uploading"
        );
    }

    #[test]
    fn a_failed_load_names_the_scene_and_the_error() {
        assert_eq!(
            failed_text("Colosseum", "HTTP 404"),
            "Could not load Colosseum: HTTP 404"
        );
    }
}
