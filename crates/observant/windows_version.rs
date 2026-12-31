//! The exe's version resource, which Installed apps, Task Manager and Explorer's Details page show.

use std::path::Path;
use std::process::Command;

/// The four numbers Windows compares: `3.1.0 (abc1234)` is 3.1.0.0.
pub fn numbers(version: &str) -> [u16; 4] {
    let mut numbers = [0; 4];
    let core = version
        .split(|c: char| !c.is_ascii_digit() && c != '.')
        .next();
    for (slot, part) in numbers.iter_mut().zip(core.unwrap_or_default().split('.')) {
        *slot = part.parse().unwrap_or(0);
    }
    numbers
}

/// The resource script naming `binary`, ObservANT and `version`.
pub fn script(binary: &str, version: &str) -> String {
    assert!(
        version.bytes().all(|b| (b' '..=b'~').contains(&b)) && !version.contains(['"', '\\']),
        "a version resource takes plain ASCII without quotes or backslashes, got {version:?}"
    );
    let [major, minor, patch, build] = numbers(version);
    let exe = format!("{binary}.exe");
    let strings: String = [
        ("CompanyName", "Kataglyphis"),
        ("FileDescription", "ObservANT"),
        ("FileVersion", version),
        ("InternalName", binary),
        ("LegalCopyright", "Copyright (c) 2025 Kataglyphis"),
        ("OriginalFilename", exe.as_str()),
        ("ProductName", "ObservANT"),
        ("ProductVersion", version),
    ]
    .iter()
    .map(|(key, value)| format!("VALUE \"{key}\", \"{value}\"\n"))
    .collect();
    // winver.h's numbers: Windows NT, an application, US English in Unicode.
    format!(
        "1 VERSIONINFO\nFILEVERSION {major},{minor},{patch},{build}\nPRODUCTVERSION {major},{minor},{patch},{build}\n\
         FILEOS 0x40004L\nFILETYPE 0x1L\n\
         BEGIN\nBLOCK \"StringFileInfo\"\nBEGIN\nBLOCK \"040904b0\"\nBEGIN\n{strings}END\nEND\n\
         BLOCK \"VarFileInfo\"\nBEGIN\nVALUE \"Translation\", 0x409, 1200\nEND\nEND\n"
    )
}

/// Compiles [`script`] and links it into `binary`, with the resource compiler the hub's icon helper takes.
pub fn add_windows_version(binary: &str, version: &str) {
    let dir = std::env::var_os("OUT_DIR").expect("Cargo did not set OUT_DIR");
    let source = Path::new(&dir).join(format!("{binary}-version.rc"));
    let resource = source.with_extension("res");
    std::fs::write(&source, script(binary, version))
        .unwrap_or_else(|error| panic!("cannot write {}: {error}", source.display()));
    let compiler = std::env::var_os("LLVM_RC")
        .or_else(|| std::env::var_os("RC"))
        .unwrap_or_else(|| "llvm-rc".into());
    let status = Command::new(&compiler)
        .arg("/fo")
        .arg(&resource)
        .arg(&source)
        .status()
        .unwrap_or_else(|error| panic!("cannot start {}: {error}", compiler.display()));
    assert!(
        status.success(),
        "version resource compilation failed: {status}"
    );
    println!("cargo:rustc-link-arg-bin={binary}={}", resource.display());
}
