//! Car, health, school, journeys, the cat and the years in London.

use super::filler::{letter, Lot, CLAUSES, LEASE};
use super::form::{docx, euro, file, mail, pdf, xlsx, Day, File};
use super::orders;

const GARAGE: &str = "Autohaus Kessel, Ringstraße 77, 12345 Musterstadt";
const INSPECTOR: &str = "Prüfstelle Musterland, Industrieweg 5, 12345 Musterstadt";
const DENTIST: &str = "Zahnarztpraxis Dr. Weidenfeld, Marktplatz 11, 12345 Musterstadt";
const SCHOOL: &str = "Grundschule am Auenpark, Schulweg 1, 12345 Musterstadt";

fn small_print(name: &str, count: usize) -> String {
    Lot::of(name).sentences(CLAUSES, count)
}

/// Day, kilometres, work done, amount in cents.
const GARAGE_BILLS: [(Day, i64, &str, i64); 6] = [
    (Day(2021, 6, 9), 31_200, "Inspektion mit Ölwechsel", 28_940),
    (
        Day(2022, 9, 20),
        48_750,
        "Bremsscheiben und Bremsbeläge vorn erneuert",
        41_275,
    ),
    (
        Day(2023, 3, 28),
        57_100,
        "Klimaanlage befüllt und auf Dichtheit geprüft",
        13_860,
    ),
    (
        Day(2024, 2, 13),
        70_300,
        "Windschutzscheibe nach Steinschlag ausgetauscht",
        15_000,
    ),
    (
        Day(2024, 10, 22),
        81_900,
        "Inspektion, Zündkerzen ersetzt",
        36_510,
    ),
    (
        Day(2025, 5, 14),
        90_400,
        "Zahnriemen und Wasserpumpe gewechselt",
        74_820,
    ),
];

fn garage_bill((day, kilometres, done, amount): (Day, i64, &str, i64)) -> File {
    let body = format!(
        "für die Arbeiten an Ihrem Fahrzeug Talvo Kombi, Kennzeichen MU-SO 418, berechnen wir:\n\n{done}\nKilometerstand: \
         {kilometres}\nMaterial: {} EUR\nArbeitslohn: {} EUR\nGesamtbetrag: {} EUR\n\n{}",
        euro(amount * 3 / 5),
        euro(amount - amount * 3 / 5),
        euro(amount),
        small_print(done, 4)
    );
    let page = letter(
        GARAGE,
        day,
        &format!("Werkstattrechnung vom {}", day.short()),
        &body,
    );
    let path = format!("Auto/Werkstatt {}-{:02}.pdf", day.0, day.1);
    file(path, day.plus(1), pdf(&[page]))
}

fn inspection(year: i64, kilometres: i64, remark: &str) -> File {
    let day = Day(year, 4, 11);
    let text = format!(
        "{INSPECTOR}\n\nBericht über die Hauptuntersuchung (TÜV)\n\nKennzeichen: MU-SO 418\nDatum: {}\nKilometerstand: \
         {kilometres}\nErgebnis: ohne erhebliche Mängel\nHinweis: {remark}\nNächste Untersuchung: 04/{}\n\n{}",
        day.short(),
        year + 2,
        small_print(remark, 4)
    );
    file(format!("Auto/TÜV {year}.pdf"), day, pdf(&[text]))
}

fn car() -> Vec<File> {
    let bought = Day(2020, 4, 3);
    let front = letter(
        GARAGE,
        bought,
        "Kaufvertrag über ein gebrauchtes Fahrzeug",
        "wir verkaufen Ihnen das folgende Fahrzeug:\n\nHersteller und Modell: Talvo Kombi 1.5\nErstzulassung: 03/2018\n\
         Kilometerstand: 22.400\nFarbe: dunkelgrün\nKaufpreis: 14.800,00 EUR\n\nDas Fahrzeug wurde bar bezahlt und mit \
         zwei Schlüsseln übergeben.",
    );
    let back = format!(
        "Zusatzvereinbarung\n\nDer Verkäufer gibt auf Motor und Getriebe eine Garantie von 36 Monaten ab der Übergabe. \
         Verschleißteile sind ausgenommen.\n\n{}",
        small_print("Kaufvertrag", 8)
    );
    let mut files: Vec<File> = GARAGE_BILLS.into_iter().map(garage_bill).collect();
    files.extend([
        inspection(2022, 43_100, "Scheibenwischer hinten porös"),
        inspection(2024, 73_800, "Bremsflüssigkeit bald wechseln"),
        inspection(2026, 104_500, "Reifenprofil vorn bei 4 mm"),
        file("Auto/Kaufvertrag.pdf", bought, pdf(&[front, back])),
        file(
            "Auto/Reifendruck.txt",
            Day(2024, 11, 3),
            "Reifendruck Talvo\nvorne 2,3 bar\nhinten 2,5 bar, voll beladen 2,9\nWinterreifen liegen bei Kessel, Regal 14\n",
        ),
    ]);
    files
}

/// Day, treatment, amount in cents.
const DENTIST_BILLS: [(Day, &str, i64); 6] = [
    (Day(2022, 11, 8), "Füllung Zahn 36, zweiflächig", 11_250),
    (
        Day(2023, 8, 17),
        "Professionelle Reinigung und Fluoridierung",
        14_380,
    ),
    (Day(2024, 6, 5), "Krone Zahn 26, Eigenanteil", 48_690),
    (Day(2024, 12, 3), "Röntgenbild und Beratung", 5_940),
    (Day(2025, 2, 19), "Knirscherschiene", 21_900),
    (Day(2025, 9, 25), "Professionelle Reinigung", 9_640),
];

fn dentist_bill((day, done, amount): (Day, &str, i64)) -> File {
    let body = format!(
        "für die Behandlung von Emil Sommerfeld am {} erlauben wir uns zu berechnen:\n\n{done}\nHonorar nach GOZ: {} \
         EUR\n\nBitte überweisen Sie den Betrag innerhalb von 30 Tagen. {}",
        day.short(),
        euro(amount),
        small_print(done, 3)
    );
    let page = letter(DENTIST, day.plus(5), "Honorarrechnung", &body);
    file(
        format!("Gesundheit/Zahnarzt {}-{:02}.pdf", day.0, day.1),
        day.plus(6),
        pdf(&[page]),
    )
}

fn health() -> Vec<File> {
    let day = Day(2025, 6, 17);
    let clinic = "Orthopädie am Stadttor, Dr. Lammers, Torgasse 4, 12345 Musterstadt";
    let knee = [
        letter(
            clinic,
            day,
            "Befund Emil Sommerfeld, rechtes Knie",
            "wir berichten über die Untersuchung vom 12. Juni 2025. Der Patient klagt seit acht Wochen über Schmerzen im \
             rechten Knie, besonders beim Treppensteigen. Eine Verletzung ist nicht erinnerlich.",
        ),
        "Untersuchung und Bilder\n\nKein Erguss, Bänder fest. In der Kernspintomografie zeigt sich eine Reizung der \
         Patellasehne ohne Riss. Der Knorpel ist altersgerecht."
            .to_owned(),
        "Empfehlung\n\nKrankengymnastik zweimal in der Woche über sechs Wochen. Bis dahin kein Joggen, Radfahren und \
         Schwimmen sind erlaubt. Abends kühlen. Eine Operation ist nicht nötig. Kontrolle im September."
            .to_owned(),
    ];
    let mut files: Vec<File> = DENTIST_BILLS.into_iter().map(dentist_bill).collect();
    files.extend([
        file("Gesundheit/Arztbrief Emil.pdf", day, pdf(&knee)),
        file(
            "Gesundheit/Impfungen Lotte.txt",
            Day(2024, 3, 12),
            "Impfungen Lotte\n\nMasern Mumps Röteln: 2016 und 2017\nTetanus: 11.03.2024, wieder fällig 2034\nFSME: 1. \
             Impfung 05.02.2024, 2. am 11.03.2024, 3. Anfang 2025\nKinderärztin Dr. Sanders, 0123 456733\n",
        ),
        file(
            "Gesundheit/Brille Nora.pdf",
            Day(2024, 8, 9),
            pdf(&["Optik Augenblick, Marktplatz 3\n\nVerordnung für Nora Sommerfeld vom 9. August 2024\n\nRechts: sph \
                   -2,25 cyl -0,50 Achse 170\nLinks: sph -1,75 cyl -0,25 Achse 15\nPupillendistanz: 62\nGestell: Modell \
                   Fjord, schwarz matt"]),
        ),
        file(
            "Gesundheit/Krankenkasse Bonus.docx",
            Day(2025, 1, 20),
            docx(&letter(
                "Krankenkasse Musterland, Kassenplatz 1, 12345 Musterstadt",
                Day(2025, 1, 20),
                "Ihr Bonusheft 2024",
                "für die nachgewiesenen Vorsorgeuntersuchungen schreiben wir Ihnen einen Bonus von 60 Euro gut. Das \
                 neue Heft für 2025 liegt bei.",
            )),
        ),
    ]);
    files
}

fn school() -> Vec<File> {
    let day = Day(2026, 3, 2);
    let trip = [
        letter(
            SCHOOL,
            day,
            "Klassenfahrt der 4b nach Kiel",
            "vom 18. bis 22. Mai 2026 fährt die Klasse 4b nach Kiel in die Jugendherberge an der Förde. Die Kinder fahren \
             mit der Bahn; Treffpunkt ist um 8:15 Uhr am Hauptbahnhof. Auf den nächsten Seiten finden Sie alles Weitere.",
        ),
        "Bezahlung\n\nBitte überweisen Sie 265 Euro bis zum 10. April 2026 auf das Konto der Schule. Taschengeld: \
         höchstens 30 Euro. Wer Unterstützung braucht, wendet sich vertraulich an das Sekretariat."
            .to_owned(),
        "In den Koffer gehören\n\nRegenjacke, Gummistiefel, Hausschuhe, Bettwäsche, Badesachen, Sonnencreme und eine \
         Taschenlampe. Bitte keine Handys und keine Spielkonsolen. Medikamente geben Sie bitte der Klassenlehrerin."
            .to_owned(),
    ];
    let days = [
        "Stunde",
        "Montag",
        "Dienstag",
        "Mittwoch",
        "Donnerstag",
        "Freitag",
    ];
    let plan = [
        ["1", "Deutsch", "Mathe", "Deutsch", "Sport", "Mathe"],
        ["2", "Mathe", "Deutsch", "Englisch", "Sport", "Deutsch"],
        ["3", "Sachkunde", "Musik", "Mathe", "Deutsch", "Kunst"],
        ["4", "Englisch", "Religion", "Sachkunde", "Mathe", "Kunst"],
    ];
    let row = |cells: &[&str]| {
        cells
            .iter()
            .map(ToString::to_string)
            .collect::<Vec<String>>()
    };
    let mut rows = vec![row(&days)];
    rows.extend(plan.iter().map(|cells| row(cells)));
    let news = |day: Day, subject: &str, body: &str| {
        let path = format!("Schule/Elternbrief {}-{:02}.docx", day.0, day.1);
        file(path, day, docx(&letter(SCHOOL, day, subject, body)))
    };
    vec![
        file("Schule/Klassenfahrt.pdf", day, pdf(&trip)),
        news(
            Day(2025, 9, 3),
            "Start ins neue Schuljahr",
            "die Klassenleitung der 4b übernimmt Herr Oltmanns. Der Elternabend ist am 17. September um 19 Uhr in Raum 12. \
             Für Kopien sammeln wir 8 Euro ein.",
        ),
        news(
            Day(2026, 2, 4),
            "Fasching und Ferien",
            "am 13. Februar feiern wir von 9 bis 11 Uhr Fasching. Die Kinder dürfen verkleidet kommen. In der Woche danach \
             sind Winterferien; der Hort bleibt geöffnet.",
        ),
        orders::school_letter(),
        file("Schule/Stundenplan Lotte.xlsx", Day(2025, 9, 5), xlsx("4b", &rows)),
        file(
            "Schule/Schulbücher.txt",
            Day(2025, 8, 20),
            "Bücher für die 4. Klasse\n- Lesebuch Papagei 4\n- Mathe Zahlenhaus 4 plus Arbeitsheft\n- Sachkunde: \
             leiht die Schule aus\n- Zeichenblock A3\n",
        ),
    ]
}

fn booking(year: i64, place: &str, from: Day, nights: i64, price: i64, more: &str) -> File {
    let until = Day(from.0, from.1, from.2 + nights);
    let body = format!(
        "Liebe Familie Sommerfeld,\n\nIhre Buchung ist bestätigt.\n\nFerienhaus: {place}\nAnreise: {} ab 15 Uhr\nAbreise: \
         {} bis 10 Uhr\nPersonen: 3\nMietpreis: {} Euro inklusive Endreinigung\n\n{more}\n\nViele Grüße\nIhr Team von \
         Ferienhaus Fernweh",
        from.german(),
        until.german(),
        euro(price)
    );
    let day = Day(year, 1, 28);
    let name = place.split(',').next().unwrap_or(place);
    file(
        format!("Reisen/Ferienhaus {name} {year}.eml"),
        day,
        mail(
            "Ferienhaus Fernweh <buchung@fernweh.example>",
            "Ihre Buchungsbestätigung",
            day,
            &body,
        ),
    )
}

fn journeys() -> Vec<File> {
    let hire = [
        "HIGHLAND CAR HIRE LTD, Airport Road, Edinburgh\n\nRental agreement no. HC-40417\n\nHirer: Emil Sommerfeld\n\
         Vehicle: compact, automatic\nCollection: 4 August 2026, Edinburgh Airport\nReturn: 15 August 2026, Edinburgh \
         Airport\nPrice: £412.00, paid in advance"
            .to_owned(),
        format!("Conditions of hire, part 1\n\n{}", Lot::of("hire1").sentences(LEASE, 8)),
        format!("Conditions of hire, part 2\n\n{}", Lot::of("hire2").sentences(LEASE, 8)),
        "Damage and fuel\n\nIf the vehicle is damaged, you pay the first £900 of any repair; windscreen and tyres are \
         included. Return it with a full tank, otherwise we charge £2.10 a litre and a service fee of £25."
            .to_owned(),
    ];
    let packing = "Packliste Urlaub\n\nAusweise, Krankenkassenkarten\nLadekabel, Adapter\nReiseapotheke\nSpiele für \
                   Lotte\nWanderschuhe\nKatze zu Oma Hilde bringen!\n";
    vec![
        booking(
            2023,
            "Blåvand, Dänemark",
            Day(2023, 7, 8),
            14,
            124_000,
            "Bettwäsche bitte mitbringen.",
        ),
        booking(
            2024,
            "Rügen, Ostsee",
            Day(2024, 8, 3),
            7,
            86_500,
            "Der Schlüssel liegt im Kasten neben der Tür.",
        ),
        booking(
            2025,
            "Bretagne, Frankreich",
            Day(2025, 8, 2),
            14,
            151_000,
            "Haustiere sind leider nicht erlaubt.",
        ),
        orders::flight(),
        file(
            "Reisen/Rental car Scotland.pdf",
            Day(2026, 2, 18),
            pdf(&hire),
        ),
        file("Reisen/Packliste.txt", Day(2025, 7, 20), packing),
    ]
}

fn cat() -> Vec<File> {
    let vet = "Tierarztpraxis Dr. Amsel, Wiesengrund 2, 12345 Musterstadt";
    let bill = |day: Day, done: &str, amount: i64| {
        let body = format!(
            "für Ihre Katze Mia berechnen wir:\n\n{done}\nGesamtbetrag: {} EUR\n\n{}",
            euro(amount),
            small_print(done, 2)
        );
        letter(vet, day, "Rechnung", &body)
    };
    let (first, second) = (Day(2024, 5, 23), Day(2025, 5, 27));
    vec![
        file(
            "Katze/Tierarzt 2024.pdf",
            first,
            pdf(&[bill(first, "Allgemeine Untersuchung, Zahnstein entfernt", 18_730)]),
        ),
        file(
            "Katze/Tierarzt 2025.pdf",
            second,
            pdf(&[bill(second, "Impfung gegen Katzenschnupfen und Tollwut, Entwurmung", 9_480)]),
        ),
        file(
            "Katze/Mia.txt",
            Day(2021, 8, 30),
            "Mia, geboren April 2021, dreifarbig, kastriert\nChip 276098106234518, registriert bei Tierfinder\nFutter: \
             morgens 60 g, abends 60 g, kein Trockenfutter mit Getreide\n",
        ),
    ]
}

fn london() -> Vec<File> {
    let day = Day(2012, 9, 1);
    let mut lot = Lot::of("London");
    let lease: Vec<String> = (1..=8)
        .map(|number| {
            let fact = match number {
                1 => "ASSURED SHORTHOLD TENANCY AGREEMENT\n\nProperty: Flat 3, 18 Harrow Lane, London\nTenant: Nora \
                      Lindqvist\nTerm: twelve months from 1 September 2012",
                2 => "Rent: £575 per calendar month, payable on the first day of each month.",
                6 => "Deposit: £1,150, held by the Tenancy Deposit Scheme and returned within ten days after the end of \
                      the tenancy, less any deductions.",
                _ => "",
            };
            format!("{fact}\n\nTerms, page {number}\n\n{}", lot.sentences(LEASE, 8))
        })
        .collect();
    vec![
        file("London/Tenancy Agreement.pdf", day, pdf(&lease)),
        file(
            "London/Scholarship.pdf",
            Day(2012, 6, 14),
            pdf(&["Harrow College London\n\n14 June 2012\n\nDear Ms Lindqvist,\n\nWe are pleased to award you the Brunner \
                   Scholarship for the academic year 2012/13. It covers your tuition fees and a grant of £4,200 for living \
                   costs, paid in three instalments.\n\nYours sincerely\nP. Hargreave, Registrar"]),
        ),
        file(
            "London/Reference Letter.docx",
            Day(2013, 7, 30),
            docx(
                "To whom it may concern\n\nNora Lindqvist worked in our library from October 2012 to July 2013. She was \
                 reliable, friendly and quick to learn. We would gladly employ her again.\n\nD. Okafor, Head Librarian",
            ),
        ),
        file(
            "London/Oyster card.txt",
            Day(2012, 9, 5),
            "Oyster card, zones 1 to 3, monthly £136.80\nbike shop near the station: Pedal & Post\n",
        ),
    ]
}

pub fn files() -> Vec<File> {
    let mut files = car();
    files.extend(health());
    files.extend(school());
    files.extend(journeys());
    files.extend(cat());
    files.extend(london());
    files
}
