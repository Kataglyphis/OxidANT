//! The Windows exe's version resource: its script on every host, and the built exe on Windows.

#[allow(dead_code)] // The build script alone runs the compiler.
#[path = "../windows_version.rs"]
mod windows_version;

use windows_version::{numbers, script};

#[test]
fn a_version_s_numbers_are_read_up_to_the_first_other_character() {
    assert_eq!(numbers("3.1.4 (abc1234)"), [3, 1, 4, 0]);
    assert_eq!(numbers("3.0.0-dev"), [3, 0, 0, 0]);
    assert_eq!(numbers("1.2.3.4"), [1, 2, 3, 4]);
    assert_eq!(numbers("nightly"), [0; 4]);
}

#[test]
fn the_script_names_the_product_the_company_and_the_whole_version() {
    let script = script("kataglyphis_observant", "3.1.4 (abc1234)");
    for line in [
        "FILEVERSION 3,1,4,0",
        "PRODUCTVERSION 3,1,4,0",
        r#"VALUE "ProductName", "ObservANT""#,
        r#"VALUE "CompanyName", "Kataglyphis""#,
        r#"VALUE "ProductVersion", "3.1.4 (abc1234)""#,
        r#"VALUE "OriginalFilename", "kataglyphis_observant.exe""#,
    ] {
        assert!(script.lines().any(|l| l == line), "{line}: {script}");
    }
}

#[test]
#[should_panic(expected = "without quotes")]
fn a_version_that_would_end_its_string_is_refused() {
    script("kataglyphis_observant", "3.0\" BEGIN");
}

/// Resource strings are UTF-16; this exe names the product nowhere else in that encoding.
#[cfg(all(windows, target_env = "msvc"))]
#[test]
fn the_built_exe_carries_the_icon_and_the_version() {
    let exe = std::fs::read(env!("CARGO_BIN_EXE_kataglyphis_observant")).unwrap();
    let holds = |needle: &[u8]| exe.windows(needle.len()).any(|w| w == needle);
    let version = kataglyphis_observant::status::VERSION;
    for text in ["ProductName\0", "ObservANT\0", "Kataglyphis\0", version] {
        let utf16: Vec<u8> = text.encode_utf16().flat_map(u16::to_le_bytes).collect();
        assert!(holds(&utf16), "no {text:?} in the exe");
    }
    if option_env!("OBSERVANT_ICON").is_none() {
        // An ICO's first image starts where its 16-byte entry, at 6, says at offset 12.
        let icon = include_bytes!("../../../images/logo.ico");
        let at = u32::from_le_bytes(icon[18..22].try_into().unwrap()) as usize;
        assert!(holds(&icon[at..]), "no icon in the exe");
    }
}
