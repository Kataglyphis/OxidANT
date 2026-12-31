//! The flat with its electricity, water and internet: bills that differ by their year, and contracts a later one replaces.

use super::filler::{letter, Lot, CLAUSES, HOUSE_CLAUSES};
use super::form::{docx, euro, file, pdf, Day, File};
use super::orders;

const OLD_POWER: &str = "Stadtwerke Musterstadt GmbH, Am Kraftwerk 1, 12345 Musterstadt";
const NEW_POWER: &str = "Nordwind Energie AG, Deichstraße 40, 12347 Neudorf";
const LANDLORD: &str = "Wohnbau Lindengrund eG, Lindenplatz 3, 12345 Musterstadt";
const NET: &str = "Flussnetz Telekommunikation GmbH, Hafenallee 12, 12346 Musterhafen";

/// Year, kilowatt-hours, the bill's amount and the advance paid a month, both in cents.
const POWER: [(i64, i64, i64, i64); 7] = [
    (2019, 2_911, 87_346, 7_000),
    (2020, 3_204, 96_120, 7_500),
    (2021, 3_178, 98_533, 8_200),
    (2022, 3_052, 118_764, 9_000),
    (2023, 2_986, 134_218, 11_000),
    (2024, 2_874, 120_477, 10_500),
    (2025, 2_790, 109_852, 9_800),
];

fn power_bill((year, used, total, advance): (i64, i64, i64, i64)) -> File {
    let sender = if year < 2024 { OLD_POWER } else { NEW_POWER };
    let day = Day(year + 1, 1, 14 + year % 9);
    let (paid, meter) = (advance * 12, 41_300 + (year - 2019) * 3_050);
    let rest = match total - paid {
        more @ 1.. => format!("Nachzahlung: {} EUR, fällig zum 15. Februar", euro(more)),
        less => format!("Guthaben: {} EUR, wird verrechnet", euro(-less)),
    };
    let front = letter(
        sender,
        day,
        &format!("Ihre Jahresabrechnung Strom {year}"),
        &format!(
            "für die Lieferung von elektrischer Energie an die Verbrauchsstelle Auenweg 7 rechnen wir den Zeitraum \
             01.01.{year} bis 31.12.{year} wie folgt ab.\n\n\
             Kundennummer: 40118223\nZählernummer: 1EMH0077{year}\n\nVerbrauch: {used} kWh\n\
             Rechnungsbetrag brutto: {} EUR\nGeleistete Abschläge: {} EUR\n{rest}\n\n\
             Die Zusammensetzung des Betrags finden Sie auf der nächsten Seite.",
            euro(total),
            euro(paid)
        ),
    );
    let net = total * 100 / 119;
    let details = format!(
        "Einzelheiten zur Jahresabrechnung Strom {year}\n\nZählerstand alt: {meter}\nZählerstand neu: {}\n\
         Arbeitspreis netto: {} EUR\nGrundpreis netto: 96,00 EUR\nUmsatzsteuer 19 %: {} EUR\n\n\
         Ihr Verbrauch im Vergleich: Ein Haushalt mit drei Personen verbraucht im Mittel 3.500 kWh im Jahr.\n\n{}",
        meter + used,
        euro(net - 9_600),
        euro(total - net),
        Lot::of(&format!("Strom{year}")).sentences(CLAUSES, 6)
    );
    let path = format!("Strom/Stromrechnung {year}.pdf");
    file(path, day.plus(2), pdf(&[front, details]))
}

fn power_contracts() -> [File; 2] {
    let old = Day(2018, 12, 3);
    let new = Day(2023, 11, 20);
    let small_print = |name| Lot::of(name).sentences(CLAUSES, 12);
    let page = |sender, day, subject, body: &str| letter(sender, day, subject, body);
    [
        file(
            "Strom/Stromvertrag Stadtwerke.pdf",
            old,
            pdf(&[
                page(
                    OLD_POWER,
                    old,
                    "Bestätigung Ihres Stromvertrags",
                    "wir freuen uns, Sie ab dem 1. Januar 2019 mit Strom zu beliefern. Tarif: Musterstrom Classic. \
                     Arbeitspreis 28,40 Cent je kWh, Grundpreis 9,52 Euro im Monat. Der Vertrag läuft bis zum 31. \
                     Dezember 2023 und kann mit einer Frist von einem Monat zum Ende des Jahres gekündigt werden.",
                ),
                small_print("alter Strom"),
            ]),
        ),
        file(
            "Strom/Stromvertrag 2024.pdf",
            new,
            pdf(&[
                page(
                    NEW_POWER,
                    new,
                    "Willkommen bei Nordwind Energie",
                    "vielen Dank für Ihren Auftrag. Ab dem 1. Januar 2024 beliefern wir Sie im Tarif Nordwind Fix. \
                     Die Kündigung bei Ihrem bisherigen Versorger haben wir übernommen. Alle Einzelheiten Ihres \
                     Vertrags stehen auf der nächsten Seite.",
                ),
                format!(
                    "Vertragsübersicht Nordwind Fix\n\nArbeitspreis: 32,90 Cent je kWh\nGrundpreis: 11,20 Euro im Monat\n\
                     Preisgarantie: bis 31. Dezember 2025\nMindestlaufzeit: 24 Monate\nKündigungsfrist: 6 Wochen zum \
                     Ende der Laufzeit\n\n{}",
                    small_print("neuer Strom")
                ),
            ]),
        ),
    ]
}

fn water(year: i64, cubic: i64, total: i64) -> File {
    let day = Day(year + 1, 3, 4);
    let body = format!(
        "für das Jahr {year} rechnen wir Trinkwasser und Schmutzwasser ab.\n\nVerbrauch: {cubic} Kubikmeter\n\
         Trinkwasser: {} EUR\nSchmutzwasser: {} EUR\nSumme: {} EUR\n\n{}",
        euro(total * 2 / 5),
        euro(total - total * 2 / 5),
        euro(total),
        Lot::of(&format!("Wasser{year}")).sentences(CLAUSES, 3)
    );
    let page = letter(
        "Wasserverband Musterland, Quellweg 2, 12345 Musterstadt",
        day,
        "Gebührenbescheid Wasser und Abwasser",
        &body,
    );
    file(
        format!("Wasser/Wasserabrechnung {year}.pdf"),
        day.plus(1),
        pdf(&[page]),
    )
}

fn internet() -> Vec<File> {
    let (old, new) = (Day(2019, 2, 11), Day(2024, 1, 30));
    let small_print = |name| Lot::of(name).sentences(CLAUSES, 8);
    let first = letter(
        NET,
        old,
        "Auftragsbestätigung Flussnetz Basis 50",
        &format!(
            "Ihr Anschluss wird am 1. März 2019 geschaltet. Sie surfen mit bis zu 50 Megabit pro Sekunde und \
             telefonieren kostenlos ins deutsche Festnetz. Monatlicher Preis: 29,99 Euro. Die Mindestlaufzeit \
             beträgt 24 Monate.\n\n{}",
            small_print("Netz alt")
        ),
    );
    let second = letter(
        NET,
        new,
        "Ihr Wechsel zu Flussnetz Komfort 250",
        &format!(
            "wie am Telefon besprochen stellen wir Ihren Anschluss zum 1. März 2024 um. Sie surfen dann mit bis zu \
             250 Megabit pro Sekunde. Monatlicher Preis: 39,99 Euro. Der bisherige Tarif endet mit der Umstellung. Den \
             neuen Router senden wir Ihnen vorab zu.\n\n{}",
            small_print("Netz neu")
        ),
    );
    let mut files = vec![
        file("Internet/Auftragsbestätigung 2019.pdf", old, pdf(&[first])),
        file("Internet/Tarifwechsel.pdf", new, pdf(&[second])),
    ];
    for month in 7..=12 {
        let day = Day(2025, month, 3);
        let calls = 40 * (month - 6) + 15;
        let body = format!(
            "Rechnung für den Monat {month:02}/2025.\n\nFlussnetz Komfort 250: 39,99 EUR\nAnrufe in Mobilfunknetze: {} \
             EUR\nRechnungsbetrag: {} EUR\n\nWir buchen den Betrag in den nächsten Tagen von Ihrem Konto ab. {}",
            euro(calls),
            euro(3_999 + calls),
            Lot::of(&format!("Telefon{month}")).sentences(CLAUSES, 2)
        );
        let page = letter(NET, day, "Ihre Telefon- und Internetrechnung", &body);
        let path = format!("Internet/Telefonrechnung 2025-{month:02}.pdf");
        files.push(file(path, day, pdf(&[page])));
    }
    files
}

/// The lease: twelve pages, whose first lists the paragraphs; what is asked for stands far behind.
fn lease() -> File {
    let day = Day(2018, 4, 12);
    let titles = [
        "Mietsache",
        "Mietzeit",
        "Miete",
        "Betriebskosten",
        "Zahlung",
        "Heizung",
        "Benutzung",
        "Hausordnung",
        "Kaution",
        "Tierhaltung",
        "Beendigung",
        "Unterschriften",
    ];
    let contents: Vec<String> = titles
        .iter()
        .zip(1..)
        .map(|(title, number)| format!("§ {number} {title} ........ Seite {number}"))
        .collect();
    let fact = |number: usize| {
        match number {
        1 => format!(
            "MIETVERTRAG über Wohnraum\n\nzwischen {LANDLORD} (Vermieter)\nund Nora und Emil Sommerfeld (Mieter)\n\n{}\n\n\
             § 1 Mietsache: Wohnung im zweiten Stock, Auenweg 7, vier Zimmer, Küche, Bad, 96 Quadratmeter.",
            contents.join("\n")
        ),
        2 => "Das Mietverhältnis beginnt am 1. Juni 2018 und läuft auf unbestimmte Zeit.".into(),
        3 => "Die Miete beträgt monatlich 890,00 Euro ohne Betriebskosten.".into(),
        4 => "Die Vorauszahlung auf die Betriebskosten beträgt 210,00 Euro im Monat.".into(),
        9 => "Zur Sicherung aller Ansprüche leistet der Mieter eine Barsicherheit von drei Monatsbeträgen, das sind \
              2.670,00 Euro. Sie ist auf einem Sparbuch anzulegen und wird mit den Zinsen zurückgezahlt."
            .into(),
        10 => "Kleintiere und eine Katze sind erlaubt. Hunde bedürfen der Zustimmung.".into(),
        11 => "Der Mieter kann bis zum dritten Werktag eines Monats zum Ablauf des übernächsten Monats kündigen.".into(),
        12 => format!("Musterstadt, {}\n\nVermieter: gez. A. Petzold\nMieter: gez. N. Sommerfeld, E. Sommerfeld", day.german()),
        _ => String::new(),
    }
    };
    let mut lot = Lot::of("Mietvertrag");
    let pages: Vec<String> = titles
        .iter()
        .zip(1..)
        .map(|(title, number)| {
            let more = lot.sentences(HOUSE_CLAUSES, 7);
            // The page of the deposit calls it otherwise, as many leases do.
            let title = if number == 9 { "Sicherheit" } else { title };
            format!(
                "{}\n\n§ {number} {title} (weitere Bestimmungen)\n{more}",
                fact(number)
            )
        })
        .collect();
    file("Wohnung/Mietvertrag.pdf", day, pdf(&pages))
}

fn rent_rise(year: i64, before: i64, after: i64, from: Day) -> File {
    let day = Day(year, 1, 22);
    let body = format!(
        "die Miete für Ihre Wohnung im Auenweg 7 ist seit mehr als fünfzehn Monaten unverändert. Mit Verweis auf den \
         Mietspiegel der Stadt bitten wir Sie um Ihre Zustimmung zu einer Anpassung.\n\nBisherige Kaltmiete: {} Euro\n\
         Neue Kaltmiete: {} Euro\nGültig ab: {}\n\nDie Vorauszahlung auf die Betriebskosten bleibt gleich. {}",
        euro(before),
        euro(after),
        from.german(),
        Lot::of(&format!("Miete{year}")).sentences(CLAUSES, 4)
    );
    let text = letter(LANDLORD, day, "Anpassung der Miete", &body);
    file(
        format!("Wohnung/Mieterhöhung {year}.docx"),
        day,
        docx(&text),
    )
}

fn service_costs(year: i64, balance: i64) -> File {
    let day = Day(year + 1, 9, 12);
    let costs = 252_000 + balance;
    let result = if balance > 0 {
        format!("Nachzahlung: {} EUR", euro(balance))
    } else {
        format!("Guthaben: {} EUR", euro(-balance))
    };
    let shares = [
        ("Grundsteuer", 12),
        ("Müllabfuhr", 9),
        ("Heizung", 48),
        ("Hausreinigung", 11),
        ("Versicherungen", 20),
    ];
    let rows: Vec<String> = shares
        .iter()
        .map(|(what, share)| format!("{what}: {} EUR", euro(costs * share / 100)))
        .collect();
    let body = format!(
        "hiermit rechnen wir die Betriebs- und Heizkosten für das Jahr {year} ab.\n\n{}\n\nIhr Anteil: {} EUR\n\
         Vorauszahlungen: 2.520,00 EUR\n{result}\n\n{}",
        rows.join("\n"),
        euro(costs),
        Lot::of(&format!("Neben{year}")).sentences(CLAUSES, 4)
    );
    let page = letter(
        LANDLORD,
        day,
        &format!("Nebenkostenabrechnung {year}"),
        &body,
    );
    file(
        format!("Wohnung/Nebenkosten {year}.pdf"),
        day.plus(3),
        pdf(&[page]),
    )
}

fn flat() -> Vec<File> {
    let rules = Lot::of("Hausordnung").sentences(HOUSE_CLAUSES, 12);
    let handover = Day(2018, 6, 1);
    vec![
        lease(),
        rent_rise(2021, 89_000, 94_000, Day(2021, 4, 1)),
        rent_rise(2024, 94_000, 101_500, Day(2024, 5, 1)),
        file(
            "Wohnung/Hausordnung.pdf",
            Day(2018, 6, 1),
            pdf(&[format!(
                "HAUSORDNUNG Auenweg 5 bis 9\n\nRuhezeiten: 13 bis 15 Uhr und 22 bis 7 Uhr.\nDer Waschkeller ist \
                 dienstags und freitags für den zweiten Stock reserviert.\n\n{rules}"
            )]),
        ),
        file(
            "Wohnung/Übergabeprotokoll.pdf",
            handover,
            pdf(&[format!(
                "Übergabeprotokoll Auenweg 7, zweiter Stock, {}\n\nÜbergebene Schlüssel: 4 Haustür, 4 Wohnungstür, 2 \
                 Briefkasten, 1 Keller\nZählerstand Strom: 41300\nMängel: Kratzer im Parkett im Flur, Silikonfuge an der \
                 Dusche schadhaft.\nDie Fuge wird bis Ende Juni erneuert.",
                handover.short()
            )]),
        ),
        file(
            "Wohnung/Heizungswartung.docx",
            Day(2025, 9, 8),
            docx(&letter(
                LANDLORD,
                Day(2025, 9, 8),
                "Wartung der Heizung",
                "am 24. September 2025 wird die Heizungsanlage im Haus gewartet. Zwischen 9 und 13 Uhr gibt es kein \
                 warmes Wasser. Bei Störungen außerhalb der Bürozeiten erreichen Sie unseren Hausmeister, Herrn \
                 Zielinski, unter 0123 456781.",
            )),
        ),
    ]
}

pub fn files() -> Vec<File> {
    let mut files: Vec<File> = POWER.into_iter().map(power_bill).collect();
    files.extend(power_contracts());
    files.extend([
        water(2022, 118, 48_710),
        water(2023, 124, 53_380),
        water(2024, 109, 49_965),
    ]);
    files.extend(internet());
    files.extend(flat());
    // The costs of a year are settled in the autumn after it.
    let balances = [
        (2020, -6_410),
        (2021, 21_235),
        (2022, 38_890),
        (2023, 14_520),
        (2024, -3_175),
    ];
    files.extend(balances.map(|(year, balance)| service_costs(year, balance)));
    files.push(orders::wifi());
    files
}
