//! Insurance, tax, work and what was bought: here most questions ask for one amount of one year.

use super::filler::{letter, Lot, CLAUSES};
use super::form::{docx, euro, file, pdf, Day, File};
use super::orders;

pub const INSURER: &str = "Nordlicht Versicherung AG, Leuchtturmweg 8, 12348 Kliffhausen";
const TAX_OFFICE: &str = "Finanzamt Musterstadt, Behördenplatz 1, 12345 Musterstadt";
const EMPLOYER: &str = "Papierwerk Auental GmbH, Mühlenstraße 60, 12345 Musterstadt";

fn small_print(name: &str, count: usize) -> String {
    Lot::of(name).sentences(CLAUSES, count)
}

fn insured(name: &str, day: Day, subject: &str, body: &str) -> File {
    let text = format!("{body}\n\n{}", small_print(name, 7));
    file(
        format!("Versicherung/{name}.pdf"),
        day,
        pdf(&[letter(INSURER, day, subject, &text)]),
    )
}

fn car_insurance(year: i64, class: i64, premium: i64) -> File {
    insured(
        &format!("Kfz-Versicherung {year}"),
        Day(year - 1, 11, 18),
        &format!("Ihre Beitragsrechnung zur Kraftfahrtversicherung {year}"),
        &format!(
            "für das Fahrzeug mit dem Kennzeichen MU-SO 418 berechnen wir für das Jahr {year} den folgenden Beitrag.\n\n\
             Schadenfreiheitsklasse: {class}\nHaftpflicht: {} EUR\nTeilkasko mit 150 EUR Selbstbeteiligung: {} EUR\n\
             Jahresbeitrag: {} EUR\n\nDer Betrag wird am 2. Januar {year} abgebucht.",
            euro(premium * 2 / 3),
            euro(premium - premium * 2 / 3),
            euro(premium)
        ),
    )
}

/// Fourteen pages of conditions; the share the traveller pays stands on page 11 and is called otherwise there.
fn travel_conditions() -> File {
    let day = Day(2023, 3, 6);
    let titles = [
        "Übersicht",
        "Versicherte Personen",
        "Versicherte Reisen",
        "Beginn und Ende",
        "Beitrag",
        "Versicherte Ereignisse",
        "Ausschlüsse",
        "Pflichten im Schadenfall",
        "Nachweise",
        "Berechnung der Entschädigung",
        "Eigenanteil",
        "Fristen",
        "Datenschutz",
        "Kontakt",
    ];
    let mut lot = Lot::of("Reiserücktritt");
    let pages: Vec<String> = titles
        .iter()
        .zip(1..)
        .map(|(title, number)| {
            let fact = match number {
                1 => "Reiserücktrittsversicherung Nordlicht Reise Plus\nBedingungen für Familie Sommerfeld, Police RR-55120\n\n\
                      Die Reiserücktrittsversicherung ersetzt die Kosten, wenn Sie eine gebuchte Reise nicht antreten können."
                    .to_owned(),
                6 => "Versichert sind schwere Erkrankung, Unfall, Verlust des Arbeitsplatzes und ein Schaden am Eigentum.".into(),
                11 => "Von jedem erstattungsfähigen Betrag tragen Sie 20 Prozent, mindestens jedoch 25 Euro je Person. Bei \
                       einem stationären Aufenthalt im Krankenhaus entfällt dieser Abzug."
                    .into(),
                14 => "Schaden melden: 0123 456700, täglich von 8 bis 20 Uhr.".into(),
                _ => String::new(),
            };
            format!("{number}. {title}\n\n{fact}\n\n{}", lot.sentences(CLAUSES, 9))
        })
        .collect();
    file(
        "Versicherung/Reiserücktritt Bedingungen.pdf",
        day,
        pdf(&pages),
    )
}

fn insurance() -> Vec<File> {
    let home = |sum: &str, premium: &str, old: &str| {
        format!(
            "hiermit bestätigen wir den Versicherungsschutz für Ihren Hausrat in der Wohnung Auenweg 7.\n\n\
             Versicherungssumme: {sum} Euro\nJahresbeitrag: {premium} Euro\nVersichert sind Feuer, Leitungswasser, Sturm \
             und Einbruch.{old}"
        )
    };
    let replaced = " Fahrräder sind bis 1.500 Euro mitversichert. Diese Police ersetzt den Vertrag aus dem Jahr 2017.";
    vec![
        insured(
            "Hausratversicherung alt",
            Day(2017, 10, 2),
            "Ihre Hausratversicherung HR-20917",
            &home("50.000", "84,60", ""),
        ),
        insured(
            "Hausratversicherung",
            Day(2023, 5, 15),
            "Ihre neue Hausratversicherung HR-61044",
            &home("72.000", "118,20", replaced),
        ),
        orders::liability(),
        car_insurance(2023, 11, 51_230),
        car_insurance(2024, 12, 54_890),
        car_insurance(2025, 13, 60_145),
        travel_conditions(),
        insured(
            "Berufsunfähigkeit Nora",
            Day(2016, 8, 22),
            "Ihre Berufsunfähigkeitsversicherung BU-33871",
            "wir bestätigen den Beginn Ihres Schutzes zum 1. September 2016.\n\nVersicherte Person: Nora Sommerfeld\n\
             Monatliche Rente: 1.400,00 Euro\nMonatlicher Beitrag: 46,75 Euro\nEnde des Vertrags: 31. August 2049",
        ),
    ]
}

fn tax_notice(year: i64, refund: i64) -> File {
    let income = 6_120_000 + (year - 2020) * 184_300;
    let front = letter(
        TAX_OFFICE,
        Day(year + 1, 8, 19),
        &format!("Bescheid für {year} über Einkommensteuer"),
        &format!(
            "Steuernummer 99/118/40223\n\nFestgesetzt werden für {year}:\nEinkommensteuer: {} EUR\nAbzüglich \
             einbehaltener Lohnsteuer: {} EUR\nErstattung: {} EUR\n\nDas Guthaben wird auf Ihr Konto überwiesen. Gegen \
             diesen Bescheid können Sie innerhalb eines Monats Einspruch einlegen.",
            euro(income * 14 / 100),
            euro(income * 14 / 100 + refund),
            euro(refund)
        ),
    );
    let details = format!(
        "Berechnung des zu versteuernden Einkommens {year}\n\nBruttoarbeitslohn: {} EUR\nWerbungskosten: {} EUR\n\
         Sonderausgaben: {} EUR\n\n{}",
        euro(income),
        euro(income * 3 / 100),
        euro(income * 11 / 100),
        small_print(&format!("Steuer{year}"), 5)
    );
    // All of them were copied from an old computer on one day.
    let path = format!("Steuer/Steuerbescheid {year}.pdf");
    file(path, Day(2025, 11, 2), pdf(&[front, details]))
}

fn payslip(month: i64) -> File {
    let bonus = if month == 6 { 85_000 } else { 0 };
    let gross = 398_000 + month * 1_500 + bonus;
    let net = 266_967 + month * 483 + bonus * 58 / 100;
    let mut rows = format!("Grundgehalt: {} EUR\n", euro(gross - bonus));
    if bonus > 0 {
        rows += &format!("Urlaubsgeld: {} EUR\n", euro(bonus));
    }
    let text = format!(
        "{EMPLOYER}\n\nGehaltsabrechnung {month:02}/2026\n\nMitarbeiterin: Nora Sommerfeld, Personalnummer 2077\n\
         Steuerklasse 4, Krankenkasse Musterland\n\n{rows}Gesamtbrutto: {} EUR\nSteuern: {} EUR\nSozialversicherung: {} \
         EUR\nAuszahlungsbetrag: {} EUR\n\nUrlaub: Anspruch 28 Tage, davon genommen {} Tage\n\n{}",
        euro(gross),
        euro((gross - net) * 2 / 5),
        euro((gross - net) - (gross - net) * 2 / 5),
        euro(net),
        month * 2,
        small_print(&format!("Gehalt{month}"), 3)
    );
    file(
        format!("Arbeit/Gehalt 2026-{month:02}.pdf"),
        Day(2026, month, 27),
        pdf(&[text]),
    )
}

fn work() -> Vec<File> {
    let day = Day(2019, 7, 8);
    let mut files: Vec<File> = (1..=6).map(payslip).collect();
    let pages = [
        format!(
            "ARBEITSVERTRAG\n\nzwischen {EMPLOYER}\nund Frau Nora Sommerfeld, Auenweg 7, 12345 Musterstadt\n\n§ 1 Frau \
             Sommerfeld wird ab dem 1. September 2019 als Sachbearbeiterin im Einkauf eingestellt.\n§ 2 Die ersten sechs \
             Monate gelten als Probezeit.\n\n{}",
            small_print("Arbeit1", 6)
        ),
        format!(
            "§ 3 Die Arbeitszeit beträgt 36 Stunden in der Woche.\n§ 4 Der Urlaub beträgt 28 Arbeitstage im Jahr.\n\n{}",
            small_print("Arbeit2", 6)
        ),
        format!(
            "§ 7 Nach der Probezeit beträgt die Kündigungsfrist drei Monate zum Ende eines Quartals.\n§ 8 Nebentätigkeiten \
             sind vorher anzuzeigen.\n\n{}",
            small_print("Arbeit3", 6)
        ),
    ];
    files.push(file("Arbeit/Arbeitsvertrag.pdf", day, pdf(&pages)));
    files.push(file(
        "Arbeit/Homeoffice Regelung.docx",
        Day(2022, 5, 16),
        docx(&format!(
            "Vereinbarung über mobiles Arbeiten\n\nFrau Sommerfeld darf an zwei Tagen in der Woche zu Hause arbeiten. Der \
             Betrieb stellt einen Rechner und einen Bildschirm. Die Vereinbarung kann mit einer Frist von vier Wochen \
             beendet werden.\n\n{}",
            small_print("Homeoffice", 5)
        )),
    ));
    files
}

/// Path, seller, day, what it was in the seller's words, the amount in cents and one more fact.
type Purchase = (
    &'static str,
    &'static str,
    Day,
    &'static str,
    i64,
    &'static str,
);

const PURCHASES: [Purchase; 11] = [
    (
        "Gartenhaus",
        "Holzhof Birkenau",
        Day(2020, 5, 7),
        "Gerätehaus Fichte 240 x 180 cm mit Boden",
        189_000,
        "Lieferung frei Bordsteinkante.",
    ),
    (
        "Waschmaschine",
        "Elektro Pfeiffer",
        Day(2021, 10, 14),
        "Waschvollautomat Alvara W7, 8 kg",
        67_900,
        "Garantie des Herstellers: fünf Jahre.",
    ),
    (
        "Sofa",
        "Möbelhaus Tannert",
        Day(2022, 2, 25),
        "Polsterecke Lund, Stoff graublau",
        124_900,
        "Die Rücknahme ist ausgeschlossen, da Sonderanfertigung.",
    ),
    (
        "Laptop Emil",
        "Computerladen Byteecke",
        Day(2023, 9, 1),
        "Notebook Corvex 14, 16 GB, 512 GB",
        94_900,
        "Seriennummer: CX14-778120.",
    ),
    (
        "Fahrrad Lotte",
        "Zweirad Ohlsen",
        Day(2024, 4, 19),
        "Kinderrad 24 Zoll, 8 Gänge, türkis",
        48_900,
        "Rahmennummer: ZO24-90417. Erste Durchsicht kostenlos.",
    ),
    (
        "Kaffeemaschine",
        "Elektro Pfeiffer",
        Day(2025, 1, 11),
        "Kaffeevollautomat Brisko C3",
        32_900,
        "Garantie des Herstellers: zwei Jahre.",
    ),
    (
        "Matratze",
        "Schlafwelt Musterstadt",
        Day(2025, 3, 21),
        "Kaltschaumkern 140 x 200 cm, Härtegrad 3",
        59_800,
        "Hundert Nächte Probeschlafen.",
    ),
    (
        "Schornsteinfeger",
        "Bezirksschornsteinfeger K. Rußig",
        Day(2025, 4, 2),
        "Überprüfung der Feuerstätte",
        6_890,
        "Nächster Termin: Frühjahr 2027.",
    ),
    (
        "Drucker",
        "Computerladen Byteecke",
        Day(2025, 7, 30),
        "Multifunktionsgerät Corvex P2",
        14_900,
        "Patronen: schwarz 201, farbig 202.",
    ),
    (
        "Staubsauger",
        "Elektro Pfeiffer",
        Day(2025, 10, 6),
        "Bodenstaubsauger Alvara S1, beutellos",
        21_900,
        "Garantie des Herstellers: drei Jahre.",
    ),
    (
        "Baumschnitt",
        "Gartenbau Efeu und Söhne",
        Day(2025, 11, 27),
        "Kronenpflege Walnuss, Abfuhr des Schnittguts",
        27_650,
        "Ausgeführt am 25. November.",
    ),
];

fn purchase((path, seller, day, what, amount, more): Purchase) -> File {
    let net = amount * 100 / 119;
    let body = format!(
        "vielen Dank für Ihren Einkauf. Wir berechnen Ihnen:\n\n1 x {what}\n\nNetto: {} EUR\nUmsatzsteuer 19 %: {} EUR\n\
         Gesamtbetrag: {} EUR\n\n{more}\nBitte bewahren Sie diese Rechnung auf. {}",
        euro(net),
        euro(amount - net),
        euro(amount),
        small_print(path, 3)
    );
    let sender = format!("{seller}, Gewerbestraße 9, 12345 Musterstadt");
    let number = Lot::of(path).below(9_000) + 1_000;
    let page = letter(
        &sender,
        day,
        &format!("Rechnung Nr. {number} vom {}", day.short()),
        &body,
    );
    file(format!("Rechnungen/{path}.pdf"), day.plus(1), pdf(&[page]))
}

pub fn files() -> Vec<File> {
    let mut files = insurance();
    files.extend(
        [
            (2020, 71_800),
            (2022, 88_300),
            (2023, 104_600),
            (2024, 93_150),
        ]
        .map(|(year, refund)| tax_notice(year, refund)),
    );
    files.extend(work());
    files.extend(PURCHASES.map(purchase));
    files.push(orders::bathroom());
    files
}
