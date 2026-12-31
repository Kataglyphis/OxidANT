//! Where things lie: the index's own folder, and whether two folders touch.

use std::path::{Path, PathBuf};

/// `%LOCALAPPDATA%\Kataglyphis\knowledge`, `$XDG_DATA_HOME/kataglyphis/knowledge` or `~/.local/share/...`: one
/// place for the app and the command line, never the roaming profile, where gigabytes do not belong.
pub fn default_dir() -> Option<PathBuf> {
    dir_from(cfg!(windows), |name| {
        std::env::var_os(name)
            .filter(|value| !value.is_empty())
            .map(PathBuf::from)
    })
}

fn dir_from(windows: bool, var: impl Fn(&str) -> Option<PathBuf>) -> Option<PathBuf> {
    if windows {
        return Some(var("LOCALAPPDATA")?.join("Kataglyphis").join("knowledge"));
    }
    let data = var("XDG_DATA_HOME").or_else(|| Some(var("HOME")?.join(".local").join("share")))?;
    Some(data.join("kataglyphis").join("knowledge"))
}

/// `path` without links and mapped drives where it exists, else as it was given.
pub fn real(path: &Path) -> PathBuf {
    path.canonicalize().unwrap_or_else(|_| path.to_path_buf())
}

/// Whether one of the two folders holds the other, or they are the same.
pub fn overlap(a: &Path, b: &Path) -> bool {
    let (a, b) = (real(a), real(b));
    a.starts_with(&b) || b.starts_with(&a)
}

/// Whether an existing `dir` lies on a network drive; a mapped letter resolves to its `\\server\share`.
#[cfg(windows)]
pub fn is_on_network(dir: &Path) -> bool {
    use std::path::{Component, Prefix};
    matches!(
        real(dir).components().next(),
        Some(Component::Prefix(p)) if matches!(p.kind(), Prefix::UNC(..) | Prefix::VerbatimUNC(..))
    )
}

#[cfg(not(windows))]
pub fn is_on_network(dir: &Path) -> bool {
    std::fs::read_to_string("/proc/self/mountinfo")
        .is_ok_and(|mounts| file_system_of(&real(dir), &mounts).is_some_and(is_network_type))
}

#[cfg(any(not(windows), test))]
fn is_network_type(name: &str) -> bool {
    matches!(
        name,
        "nfs"
            | "nfs4"
            | "cifs"
            | "smb3"
            | "smbfs"
            | "9p"
            | "afs"
            | "ceph"
            | "fuse.sshfs"
            | "fuse.rclone"
    )
}

/// The type of the deepest mount over `dir`, from `/proc/self/mountinfo`; a later mount hides an earlier one.
#[cfg(any(not(windows), test))]
fn file_system_of<'a>(dir: &Path, mounts: &'a str) -> Option<&'a str> {
    let mut best: Option<(usize, &str)> = None;
    for line in mounts.lines() {
        let (Some(point), Some((_, tail))) = (line.split(' ').nth(4), line.split_once(" - "))
        else {
            continue;
        };
        // The kernel writes a space in a mount point as \040.
        let point = PathBuf::from(point.replace("\\040", " "));
        let depth = point.components().count();
        if dir.starts_with(&point) && best.is_none_or(|(known, _)| depth >= known) {
            best = tail.split(' ').next().map(|kind| (depth, kind));
        }
    }
    best.map(|(_, kind)| kind)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_index_has_one_place_per_system() {
        let var = |name: &str| match name {
            "LOCALAPPDATA" => Some(PathBuf::from("local")),
            "HOME" => Some(PathBuf::from("home")),
            _ => None,
        };
        let expect = |parts: &[&str]| Some(parts.iter().collect::<PathBuf>());
        assert_eq!(
            dir_from(true, var),
            expect(&["local", "Kataglyphis", "knowledge"])
        );
        assert_eq!(
            dir_from(false, var),
            expect(&["home", ".local", "share", "kataglyphis", "knowledge"])
        );
        assert_eq!(
            dir_from(false, |name| (name == "XDG_DATA_HOME")
                .then(|| PathBuf::from("data"))),
            expect(&["data", "kataglyphis", "knowledge"])
        );
        assert_eq!(dir_from(true, |_| None), None);
    }

    #[test]
    fn a_network_mount_is_known_by_its_deepest_type() {
        let mounts = "21 1 8:1 / / rw - ext4 /dev/sda1 rw\n\
                      30 21 0:40 / /mnt/my\\040nas rw shared:1 - cifs //box/share rw\n\
                      31 30 8:2 / /mnt/my\\040nas/local rw - xfs /dev/sdb1 rw\n";
        let kind = |dir: &str| file_system_of(Path::new(dir), mounts);
        assert_eq!(kind("/home/x"), Some("ext4"));
        assert_eq!(kind("/mnt/my nas/docs"), Some("cifs"));
        assert_eq!(kind("/mnt/my nas/local/x"), Some("xfs"));
        assert!(is_network_type("cifs") && !is_network_type("ext4"));
    }

    #[test]
    fn folders_overlap_only_along_whole_names() {
        let dir = tempfile::tempdir().unwrap();
        let (a, ab, inner) = (
            dir.path().join("a"),
            dir.path().join("ab"),
            dir.path().join("a").join("b"),
        );
        for path in [&a, &ab, &inner] {
            std::fs::create_dir_all(path).unwrap();
        }
        assert!(overlap(&a, &inner) && overlap(&inner, &a) && overlap(&a, &a));
        assert!(!overlap(&a, &ab));
        assert!(!is_on_network(&a));
    }
}
