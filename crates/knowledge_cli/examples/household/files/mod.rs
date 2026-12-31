//! A made-up household for `knowledge measure`. No person, company, address or number in it is real.

mod filler;
mod form;
mod home;
mod life;
mod manuals;
mod money;
mod notes;
mod orders;

use std::fs;
use std::io;
use std::path::Path;

use form::{docx, file, pdf, scan, zipped};
pub use form::{Day, File};

/// Asks for a password. Its text would tell the refund of 2021.
const LOCKED: &[u8] = include_bytes!("../../../../knowledge/tests/files/password.pdf");
/// The folder of the manuals, for `approve --apart`.
pub const MASS_FOLDER: &str = "Handbücher";

/// Files nothing is read from: scans, photos, sound, an archive, one with a password and one cut off.
fn unreadable() -> Vec<File> {
    let ferry = docx("Fährticket Hirtshals, 8. Juli 2023, 1 PKW, 3 Personen, 214,00 EUR");
    let mut files = vec![
        file("Schule/Zeugnis Lotte 2025.pdf", Day(2025, 7, 30), scan(2)),
        file("Gesundheit/Impfpass Emil.pdf", Day(2021, 12, 14), scan(4)),
        file(
            "Urkunden/Geburtsurkunde Lotte.pdf",
            Day(2015, 11, 2),
            scan(1),
        ),
        file("Urkunden/Heiratsurkunde.pdf", Day(2014, 6, 28), scan(1)),
        file("Steuer/Steuerbescheid 2021.pdf", Day(2025, 11, 2), LOCKED),
        file("Reisen/Fähre 2023.docx", Day(2023, 2, 11), &ferry[..60]),
        file(
            "Auto/Fahrzeugschein.jpg",
            Day(2020, 4, 3),
            "a photo of the papers",
        ),
        file("Notizen/Sprachnotiz.m4a", Day(2025, 11, 5), "a voice"),
        file(
            "Backup Handy.zip",
            Day(2024, 7, 1),
            zipped("contacts.txt", "Marie, Ben"),
        ),
    ];
    files.extend((1..=5).map(|number| {
        let path = format!("Fotos/Dänemark 2023/DSC_{number:04}.jpg");
        file(path, Day(2023, 7, 8 + number), format!("photo {number}"))
    }));
    files
}

/// Files that come after the reading, so that the index knows only their names.
pub fn late_files() -> Vec<File> {
    let day = Day(2026, 11, 24);
    vec![
        file(
            "Neu/Angebot Solaranlage.pdf",
            day,
            pdf(&["Solarteam Sonnenhof\n\nAngebot über eine Anlage auf dem Garagendach mit 8 Modulen\nFestpreis: 7.350,00 EUR"]),
        ),
        file(
            "Neu/Vollmacht Hilde.docx",
            day,
            docx("Vollmacht\n\nIch, Hilde Sommerfeld, bevollmächtige Nora Sommerfeld, meine Post zu öffnen."),
        ),
        file(
            "Neu/Dachdecker 2026.pdf",
            day,
            pdf(&["Dachdecker Ziegelmann\n\nRechnung Nr. 88, Garage neu eingedeckt\nGesamtbetrag: 2.940,00 EUR"]),
        ),
    ]
}

/// Everything the index reads or tries to read.
pub fn files() -> Vec<File> {
    let mut files = home::files();
    files.extend(money::files());
    files.extend(life::files());
    files.extend(notes::files());
    files.extend(orders::files());
    files.extend(manuals::files());
    files.extend(unreadable());
    files
}

/// Writes `files` below `folder`, each with its own date.
pub fn write(folder: &Path, files: &[File]) -> io::Result<()> {
    for file in files {
        let path = folder.join(&file.path);
        fs::create_dir_all(path.parent().unwrap_or(folder))?;
        // An existing file may be somebody's own.
        let mut to = fs::File::create_new(&path)?;
        io::Write::write_all(&mut to, &file.bytes)?;
        to.set_modified(file.day.time())?;
    }
    Ok(())
}
