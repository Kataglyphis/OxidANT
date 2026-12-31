//! The limits `shaders/common/limits.slang` and the alpha modes `alpha_mode.slang` declare, read at compile time, so Rust cannot drift from the shaders.

/// The shaders' file, which C++ includes too.
pub const LIMITS_SLANG: &str = include_str!("../../../shaders/common/limits.slang");

/// Shadow cascades, one light_space matrix each.
pub const CASCADE_COUNT: usize = declared(slang_int(LIMITS_SLANG, "CASCADE_COUNT")) as usize;
const _: () = assert!(
    slang_int(LIMITS_SLANG, "CASCADE_COUNT").is_some(),
    "limits.slang declares no `static const int CASCADE_COUNT = <n>;`"
);

/// The last share of a cascade's slice, in percent, that fades into the next.
pub const CASCADE_FADE_PERCENT: u32 = declared(slang_int(LIMITS_SLANG, "CASCADE_FADE_PERCENT"));
const _: () = assert!(
    slang_int(LIMITS_SLANG, "CASCADE_FADE_PERCENT").is_some(),
    "limits.slang declares no `static const int CASCADE_FADE_PERCENT = <n>;`"
);

/// The widest PCF kernel radius.
pub const MAX_PCF_RADIUS: u32 = declared(slang_int(LIMITS_SLANG, "MAX_PCF_RADIUS"));
const _: () = assert!(
    slang_int(LIMITS_SLANG, "MAX_PCF_RADIUS").is_some(),
    "limits.slang declares no `static const int MAX_PCF_RADIUS = <n>;`"
);

/// The tiled punctual lighting's tile edge in pixels; each fragment iterates only its tile's lights.
pub const LIGHT_TILE_SIZE: u32 = declared(slang_int(LIMITS_SLANG, "LIGHT_TILE_SIZE"));
const _: () = assert!(
    slang_int(LIMITS_SLANG, "LIGHT_TILE_SIZE").is_some(),
    "limits.slang declares no `static const int LIGHT_TILE_SIZE = <n>;`"
);

/// Most lights one tile lists; a tile more lights overlap lists none, and the shader takes them all.
pub const MAX_LIGHTS_PER_TILE: u32 = declared(slang_int(LIMITS_SLANG, "MAX_LIGHTS_PER_TILE"));
const _: () = assert!(
    slang_int(LIMITS_SLANG, "MAX_LIGHTS_PER_TILE").is_some(),
    "limits.slang declares no `static const int MAX_LIGHTS_PER_TILE = <n>;`"
);

/// The most punctual lights either renderer packs.
pub const MAX_PUNCTUAL_LIGHTS: usize =
    declared(slang_int(LIMITS_SLANG, "MAX_PUNCTUAL_LIGHTS")) as usize;
const _: () = assert!(
    slang_int(LIMITS_SLANG, "MAX_PUNCTUAL_LIGHTS").is_some(),
    "limits.slang declares no `static const int MAX_PUNCTUAL_LIGHTS = <n>;`"
);

/// The fog volume's width in texels, over the whole view.
pub const FOG_COLUMNS: u32 = declared(slang_int(LIMITS_SLANG, "FOG_COLUMNS"));
const _: () = assert!(
    slang_int(LIMITS_SLANG, "FOG_COLUMNS").is_some(),
    "limits.slang declares no `static const int FOG_COLUMNS = <n>;`"
);

/// Its height.
pub const FOG_ROWS: u32 = declared(slang_int(LIMITS_SLANG, "FOG_ROWS"));
const _: () = assert!(
    slang_int(LIMITS_SLANG, "FOG_ROWS").is_some(),
    "limits.slang declares no `static const int FOG_ROWS = <n>;`"
);

/// Its depth, whose slices thicken away from the eye.
pub const FOG_SLICES: u32 = declared(slang_int(LIMITS_SLANG, "FOG_SLICES"));
const _: () = assert!(
    slang_int(LIMITS_SLANG, "FOG_SLICES").is_some(),
    "limits.slang declares no `static const int FOG_SLICES = <n>;`"
);

/// Columns to a side of the workgroup that fills it.
pub const FOG_WORKGROUP: u32 = declared(slang_int(LIMITS_SLANG, "FOG_WORKGROUP"));
const _: () = assert!(
    slang_int(LIMITS_SLANG, "FOG_WORKGROUP").is_some(),
    "limits.slang declares no `static const int FOG_WORKGROUP = <n>;`"
);

/// glTF's alpha modes as both renderers' materials code them, which C++ includes too.
pub const ALPHA_MODE_SLANG: &str = include_str!("../../../shaders/common/alpha_mode.slang");

/// OPAQUE: alpha is ignored.
pub const ALPHA_OPAQUE: u32 = declared(slang_int(ALPHA_MODE_SLANG, "ALPHA_OPAQUE"));
const _: () = assert!(
    slang_int(ALPHA_MODE_SLANG, "ALPHA_OPAQUE").is_some(),
    "alpha_mode.slang declares no `static const int ALPHA_OPAQUE = <n>;`"
);

/// MASK: cut out below the cutoff.
pub const ALPHA_MASK: u32 = declared(slang_int(ALPHA_MODE_SLANG, "ALPHA_MASK"));
const _: () = assert!(
    slang_int(ALPHA_MODE_SLANG, "ALPHA_MASK").is_some(),
    "alpha_mode.slang declares no `static const int ALPHA_MASK = <n>;`"
);

/// BLEND: composited back to front.
pub const ALPHA_BLEND: u32 = declared(slang_int(ALPHA_MODE_SLANG, "ALPHA_BLEND"));
const _: () = assert!(
    slang_int(ALPHA_MODE_SLANG, "ALPHA_BLEND").is_some(),
    "alpha_mode.slang declares no `static const int ALPHA_BLEND = <n>;`"
);

/// A declared limit; each const's `assert!` beside it turns a missing one into a compile error.
const fn declared(value: Option<u32>) -> u32 {
    match value {
        Some(value) => value,
        None => 0,
    }
}

/// The value of the first `static const int <name> = <digits>;` line of `source`, or `None`.
#[must_use]
pub const fn slang_int(source: &str, name: &str) -> Option<u32> {
    const PREFIX: &[u8] = b"static const int ";
    let text = source.as_bytes();
    let name = name.as_bytes();
    let mut line = 0;
    while line < text.len() {
        let mut end = line;
        while end < text.len() && text[end] != b'\n' {
            end += 1;
        }
        let mut at = line;
        while at < end && (text[at] == b' ' || text[at] == b'\t') {
            at += 1;
        }
        if starts_with(text, at, end, PREFIX) && starts_with(text, at + PREFIX.len(), end, name) {
            if let Some(value) = assigned_digits(text, at + PREFIX.len() + name.len(), end) {
                return Some(value);
            }
        }
        line = end + 1;
    }
    None
}

const fn starts_with(text: &[u8], at: usize, end: usize, word: &[u8]) -> bool {
    if at + word.len() > end {
        return false;
    }
    let mut i = 0;
    while i < word.len() {
        if text[at + i] != word[i] {
            return false;
        }
        i += 1;
    }
    true
}

/// ` = <digits>;` from `at`; a longer identifier or a non-literal value is no match.
const fn assigned_digits(text: &[u8], mut at: usize, end: usize) -> Option<u32> {
    while at < end && text[at] == b' ' {
        at += 1;
    }
    if at >= end || text[at] != b'=' {
        return None;
    }
    at += 1;
    while at < end && text[at] == b' ' {
        at += 1;
    }
    let mut value: u32 = 0;
    let mut digits = 0;
    while at < end && text[at].is_ascii_digit() {
        value = match value.checked_mul(10) {
            Some(scaled) => match scaled.checked_add((text[at] - b'0') as u32) {
                Some(sum) => sum,
                None => return None,
            },
            None => return None,
        };
        digits += 1;
        at += 1;
    }
    while at < end && text[at] == b' ' {
        at += 1;
    }
    if digits == 0 || at >= end || text[at] != b';' {
        return None;
    }
    Some(value)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_a_declared_constant_and_ignores_longer_names_and_comments() {
        let source =
            "// static const int A = 9;\nstatic const int AB = 2;\n  static const int A = 7;\n";
        assert_eq!(slang_int(source, "A"), Some(7));
        assert_eq!(slang_int(source, "AB"), Some(2));
        assert_eq!(slang_int(source, "B"), None);
    }

    #[test]
    fn rejects_a_value_that_is_no_literal() {
        assert_eq!(slang_int("static const int A = B;\n", "A"), None);
        assert_eq!(slang_int("static const int A = 3\n", "A"), None);
        assert_eq!(slang_int("static const int A = 99999999999;\n", "A"), None);
        assert_eq!(slang_int("static const int A = 4294967296;\n", "A"), None);
        assert_eq!(
            slang_int("static\nstatic const int A = 7 ;\n", "A"),
            Some(7)
        );
        assert_eq!(
            slang_int("static const int A = 4294967295;\n", "A"),
            Some(u32::MAX)
        );
    }

    #[test]
    fn a_declared_limit_is_its_value_and_a_missing_one_is_zero() {
        assert_eq!(declared(Some(7)), 7);
        assert_eq!(declared(None), 0);
    }

    #[test]
    fn the_limits_file_holds_only_lines_cpp_can_include() {
        for line in LIMITS_SLANG.lines().map(str::trim) {
            assert!(
                line.is_empty() || line.starts_with("//") || line.starts_with("static const int "),
                "limits.slang line C++ cannot include: {line}"
            );
        }
        assert_eq!((CASCADE_COUNT, CASCADE_FADE_PERCENT), (3, 10));
        assert_eq!(MAX_PCF_RADIUS, 5);
        assert_eq!(
            (LIGHT_TILE_SIZE, MAX_LIGHTS_PER_TILE, MAX_PUNCTUAL_LIGHTS),
            (16, 32, 256)
        );
    }

    #[test]
    fn the_alpha_modes_are_three_distinct_codes_cpp_can_include() {
        for line in ALPHA_MODE_SLANG.lines().map(str::trim) {
            assert!(
                line.is_empty() || line.starts_with("//") || line.starts_with("static const int "),
                "alpha_mode.slang line C++ cannot include: {line}"
            );
        }
        assert_eq!((ALPHA_OPAQUE, ALPHA_MASK, ALPHA_BLEND), (0, 1, 2));
    }
}

#[cfg(test)]
mod one_home {
    use std::path::{Path, PathBuf};

    const NAMES: [&str; 6] = [
        "CASCADE_COUNT",
        "CASCADE_FADE_PERCENT",
        "MAX_PCF_RADIUS",
        "LIGHT_TILE_SIZE",
        "MAX_LIGHTS_PER_TILE",
        "MAX_PUNCTUAL_LIGHTS",
    ];

    fn files(root: &Path, extension: &str, out: &mut Vec<PathBuf>) {
        let entries = std::fs::read_dir(root).expect("a workspace directory");
        for entry in entries.flatten() {
            let path = entry.path();
            let skipped = path
                .file_name()
                .is_some_and(|name| name == "target" || name == "third_party" || name == ".git");
            if path.is_dir() && !skipped {
                files(&path, extension, out);
            } else if path.extension().is_some_and(|ext| ext == extension) {
                out.push(path);
            }
        }
    }

    /// Lines of `extension` files under `root` that give one of the limits a literal value of their own.
    fn redeclarations(
        root: &Path,
        extension: &str,
        declares: impl Fn(&str, &str) -> bool,
    ) -> Vec<String> {
        let mut paths = Vec::new();
        files(root, extension, &mut paths);
        let mut found = Vec::new();
        for path in paths
            .iter()
            .filter(|path| !path.ends_with("common/limits.slang"))
        {
            let text = std::fs::read_to_string(path).expect("a readable source");
            for line in text
                .lines()
                .map(str::trim)
                .filter(|line| !line.starts_with("//"))
            {
                if NAMES.iter().any(|name| declares(line, name)) {
                    found.push(format!("{}: {line}", path.display()));
                }
            }
        }
        found
    }

    fn workspace() -> PathBuf {
        Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
    }

    #[test]
    fn no_shader_redeclares_a_limit() {
        let found = redeclarations(&workspace().join("shaders"), "slang", |line, name| {
            line.starts_with("static const") && line.contains(&format!(" {name} ="))
        });
        assert!(found.is_empty(), "import limits instead: {found:#?}");
    }

    #[test]
    fn no_rust_constant_repeats_a_limit() {
        let found = redeclarations(&workspace().join("crates"), "rs", |line, name| {
            let Some(rest) = line
                .split_once(&format!("const {name}:"))
                .map(|(_, rest)| rest)
            else {
                return false;
            };
            rest.split_once('=')
                .is_some_and(|(_, value)| value.trim().starts_with(|c: char| c.is_ascii_digit()))
        });
        assert!(
            found.is_empty(),
            "use kataglyphis_render_core::shader_limits: {found:#?}"
        );
    }
}
