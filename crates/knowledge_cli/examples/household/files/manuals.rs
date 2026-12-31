//! The mass folder: long manuals that say "Garantie", "Rechnung" and "Wasser" on most of their pages.

use super::filler::{Lot, MANUAL};
use super::form::{file, pdf, Day, File};

/// Name, year, pages and what only this manual says, on its last page but one.
const MANUALS: [(&str, i64, usize, &str); 19] = [
    ("Waschmaschine Alvara W7", 2021, 44, "E05: Tür nicht geschlossen. E12: Kein Zulauf, Wasserhahn öffnen und Sieb reinigen."),
    ("Spülmaschine Brisko D4", 2019, 36, "E09: Salz nachfüllen. E18: Das Wasser läuft nicht ab. Siphon und Ablaufschlauch auf Verstopfung prüfen, dann neu starten."),
    ("Trockner Alvara T2", 2021, 28, "E18: Flusensieb verstopft. E21: Behälter leeren."),
    ("Kühlschrank Corvex K9", 2018, 24, "Abtauen: Regler auf null und über Nacht offen lassen."),
    ("Backofen Brisko H6", 2018, 40, "Selbstreinigung: drei Stunden bei höchster Stufe, vorher Bleche entnehmen."),
    ("Kaffeevollautomat Brisko C3", 2025, 32, "Entkalken: nach 200 Tassen, Programm P4 starten."),
    ("Staubsauger Alvara S1", 2025, 16, "Blinkt die rote Lampe, ist der Behälter voll."),
    ("Router Flussnetz R2", 2024, 48, "Werkseinstellung: Taste auf der Rückseite zehn Sekunden drücken."),
    ("Drucker Corvex P2", 2025, 60, "Papierstau: hintere Klappe öffnen und das Blatt nach oben ziehen."),
    ("Notebook Corvex 14", 2023, 72, "Akku kalibrieren: einmal vollständig entladen und wieder laden."),
    ("Heizkörperregler Fjord", 2019, 12, "Frostschutz: Symbol Schneeflocke, entspricht sechs Grad."),
    ("Rauchmelder Alvara R1", 2018, 8, "Ein kurzer Ton in der Minute bedeutet: Batterie wechseln."),
    ("Fahrradcomputer Tempo", 2024, 14, "Radumfang für 24 Zoll: 1915 eingeben."),
    ("Bohrmaschine Corvex B8", 2017, 20, "Kohlebürsten nach 150 Stunden ersetzen."),
    ("Rasenmäher Efeu 40", 2020, 26, "Messer im Winter schärfen lassen, Zündkerze abziehen."),
    ("Nähmaschine Fadenfroh", 2016, 34, "Unterfaden bildet Schlaufen: Oberfaden neu einfädeln."),
    ("Küchenwaage Alvara G5", 2022, 6, "Anzeige springt: auf festen Untergrund stellen und neu einschalten."),
    ("Autoradio Talvo", 2020, 52, "Code nach Batteriewechsel eingeben: steht auf der Karte im Handschuhfach."),
    ("Luftentfeuchter Brisko L1", 2023, 18, "Behälter fasst zwei Liter; ist er voll, stoppt das Gerät."),
];

pub fn files() -> Vec<File> {
    let manual = |(name, year, count, last): (&str, i64, usize, &str)| {
        let mut lot = Lot::of(name);
        let pages: Vec<String> = (1..=count)
            .map(|page| {
                let head = if page == 1 {
                    "Bedienungsanleitung und Garantie"
                } else {
                    "Bedienung"
                };
                let fact = if page + 1 == count { last } else { "" };
                format!(
                    "{name}\n{head}, Seite {page}\n\n{fact}\n\n{}",
                    lot.sentences(MANUAL, 9)
                )
            })
            .collect();
        file(
            format!("Handbücher/{name}.pdf"),
            Day(year, 6, 15),
            pdf(&pages),
        )
    };
    MANUALS.map(manual).into()
}
