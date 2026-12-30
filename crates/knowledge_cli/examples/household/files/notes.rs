//! Notes, tables and mails: short, untidy, and named by whoever wrote them.

use super::form::{file, mail, xlsx, Day, File};

const CAKE: &str = "Omas Apfelkuchen\n\nVon Hilde, aufgeschrieben an Weihnachten 2019. Sie hat ihn schon von ihrer Mutter, und \
in jeder Familie schmeckt er ein wenig anders. Die Äpfel müssen säuerlich sein, am besten aus dem Garten von nebenan. Wer \
keine Springform hat, nimmt ein kleines Blech und die Hälfte mehr von allem.\n\nZutaten\n- 250 g Mehl\n- 160 g Zucker\n- 125 g \
weiche Butter\n- 3 Eier\n- 1 Päckchen Backpulver\n- 5 Esslöffel Milch\n- 5 säuerliche Äpfel\n- Zimt, eine Prise Salz\n\nDer \
Teig\nZuerst die Butter mit dem Zucker rühren, bis die Masse hell wird. Das dauert länger, als man denkt, und Hilde sagt, genau \
hier machen es alle falsch. Dann kommen die Eier dazu, eins nach dem anderen, und jedes wird eine Minute untergerührt. Mehl, \
Backpulver und Salz mischen und mit der Milch im Wechsel dazugeben. Der Teig soll schwer vom Löffel fallen. Ist er zu fest, \
hilft ein weiterer Löffel Milch, ist er zu weich, etwas Mehl.\n\nDie Äpfel\nSchälen, vierteln, das Kernhaus herausschneiden und \
die runde Seite mit dem Messer fein einritzen, aber nicht ganz durchschneiden. Mit etwas Zitronensaft beträufeln, damit sie \
nicht braun werden. Die Form fetten und mit Bröseln ausstreuen, den Teig hineingeben und glatt streichen. Die Viertel mit der \
runden Seite nach oben dicht an dicht darauf setzen und ein wenig hineindrücken. Zimt und einen Löffel Zucker darüber.\n\nUnd \
wenn Besuch kommt\nMan kann alles am Vorabend vorbereiten und kalt stellen. Lotte mag es lieber ohne Zimt, dann einfach nur eine \
Hälfte bestreuen. Übrig gebliebene Eiweiße lassen sich einfrieren. Hilde stellt immer eine Schale mit Wasser dazu, damit nichts \
austrocknet, und sie öffnet die Tür auf keinen Fall vor der Hälfte der Zeit.\n\nZum Schluss\nAuf der mittleren Schiene bei 175 \
Grad Umluft 55 Minuten. Mit einem Holzstäbchen prüfen. In der Form abkühlen lassen, dann mit Puderzucker bestäuben und mit \
Sahne servieren.\n";

const WAFFLES: &str = "Waffeln für den Kindergeburtstag (reicht für 12)\n\n200 g Butter, 90 g Zucker, 4 Eier, 400 g Mehl, ein \
halber Liter Milch, Vanille.\nAlles verrühren, 20 Minuten stehen lassen, dann backen.\nPuderzucker nicht vergessen, Kirschen \
sind im Keller.\n";

fn notes() -> Vec<File> {
    [
        ("Omas Kuchen", Day(2019, 12, 27), CAKE),
        ("Waffeln", Day(2023, 5, 13), WAFFLES),
        (
            "Fenster Maße",
            Day(2022, 10, 2),
            "Fenster für Rollos ausgemessen\nWohnzimmer 118 x 142\nSchlafzimmer 98 x 142\nLotte 98 x 120, klemmt links\nBad \
             58 x 80 Milchglas\n",
        ),
        (
            "Geschenke",
            Day(2025, 12, 1),
            "Ideen für Weihnachten\nLotte: Mikroskop oder Malkoffer\nEmil: Stirnlampe\nHilde: Fotokalender, Tee\nNora: \
             Konzertkarten\nNachbarn: Plätzchen\n",
        ),
        (
            "Garten",
            Day(2025, 4, 26),
            "Beet hinten: Tomaten (3), Zucchini (1), Bohnen\nBeet vorne: Erdbeeren, Schnittlauch\nRasen im April kalken\n\
             Walnuss im Herbst schneiden lassen, Angebot holen\n",
        ),
        (
            "Umzug 2018",
            Day(2018, 5, 20),
            "Umzug 1. Juni\nTransporter bei Kessel, 89 Euro am Tag\n40 Kartons, Helfer: Ben, Marie, Opa\nPost umleiten, \
             Einwohnermeldeamt, neue Schilder\nAlte Wohnung streichen!\n",
        ),
        (
            "Elternabend",
            Day(2025, 9, 17),
            "Elternabend 4b\nHerr Oltmanns neu\nKlassenfahrt im Mai, Ziel wird noch abgestimmt (Kiel oder Harz)\nKasse macht \
             Frau Demir\nHandys bleiben im Ranzen\n",
        ),
        (
            "Bücher verliehen",
            Day(2024, 2, 4),
            "Der lange Winter -> Marie\nKochbuch Italien -> Ben, seit August\nAtlas -> Schule\n",
        ),
        (
            "Fahrrad reparieren",
            Day(2023, 4, 15),
            "Schlauch 28 Zoll, Autoventil\nKette nach 3000 km wechseln\nBremsen quietschen: Felge entfetten\nOhlsen hat \
             samstags bis 13 Uhr auf\n",
        ),
        (
            "Filmabend",
            Day(2024, 11, 29),
            "Noch sehen: Der Leuchtturm, Pinguine im Sturm, Die Reise nach Samarkand\nPopcorn süß für Lotte\n",
        ),
        (
            "Oma Hilde",
            Day(2025, 2, 8),
            "Hilde\nTelefon 0123 456712\nHausarzt Dr. Brandt, montags geschlossen\nSchlüssel liegt bei Frau Winkler, erster \
             Stock\nmag keine Rosinen\n",
        ),
    ]
    .map(|(name, day, text)| file(format!("Notizen/{name}.txt"), day, text))
    .into()
}

fn table(name: &str, day: Day, sheet: &str, text: &str) -> File {
    let rows: Vec<Vec<String>> = text
        .lines()
        .map(|line| line.split(';').map(str::to_owned).collect())
        .collect();
    file(format!("Tabellen/{name}.xlsx"), day, xlsx(sheet, &rows))
}

/// Every month's spending of one year, so a sum or a month can be asked for.
fn spending() -> File {
    let mut text = "Monat;Lebensmittel;Tanken;Freizeit;Kleidung".to_owned();
    let months = [
        "Januar",
        "Februar",
        "März",
        "April",
        "Mai",
        "Juni",
        "Juli",
        "August",
        "September",
        "Oktober",
        "November",
        "Dezember",
    ];
    for (month, number) in months.iter().zip(1..) {
        let row = [
            612 + number * 7,
            140 + number * 3 % 40,
            95 + number * 13 % 70,
            60 + number * 29 % 90,
        ];
        let cells: Vec<String> = row.iter().map(ToString::to_string).collect();
        text += &format!("\n{month};{}", cells.join(";"));
    }
    table("Ausgaben 2025", Day(2025, 12, 31), "Ausgaben", &text)
}

fn tables() -> Vec<File> {
    vec![
        spending(),
        table(
            "Geburtstage",
            Day(2024, 1, 3),
            "Geburtstage",
            "Name;Geburtstag;Geschenk zuletzt\nLotte;21. Oktober 2015;Fernglas\nEmil;4. März 1984;Werkzeugkasten\nNora;17. \
             Juli 1986;Armbanduhr\nHilde;30. November 1951;Teekanne\nBen;9. Juni 1985;Buch",
        ),
        table(
            "Inventar Keller",
            Day(2022, 3, 19),
            "Keller",
            "Kiste;Inhalt\n1;Weihnachtsschmuck\n2;Babykleidung\n3;Campinggeschirr\n4;Skisachen\n5;Alte Schallplatten\n6;Farbe \
             und Pinsel",
        ),
        file(
            "Tabellen/Stromzähler.csv",
            Day(2025, 12, 30),
            "Datum;Stand\n2025-03-31;60310\n2025-06-30;60920\n2025-09-30;61560\n2025-12-30;62390\n",
        ),
    ]
}

const HOUSE: &str = "Wohnbau Lindengrund <service@lindengrund.example>";

/// File name, sender, subject, day and text.
const MAILS: [(&str, &str, &str, Day, &str); 11] = [
    ("Heizung", HOUSE, "Ausfall der Heizung", Day(2025, 1, 13), "Liebe Mieterinnen und Mieter,\n\nseit heute früh ist die \
     Heizung im Auenweg 5 bis 9 gestört. Der Monteur ist bestellt. Wir melden uns, sobald alles läuft.\n\nIhre Hausverwaltung"),
    ("Treppenhaus", HOUSE, "Neue Reinigungsfirma", Day(2025, 3, 3), "Liebe Mieterinnen und Mieter,\n\nab April reinigt die \
     Firma Blitzblank donnerstags das Treppenhaus. Bitte stellen Sie an diesem Tag keine Schuhe vor die Tür.\n\nIhre \
     Hausverwaltung"),
    ("Aufzug", HOUSE, "Aufzug außer Betrieb", Day(2025, 10, 20), "Liebe Mieterinnen und Mieter,\n\nder Aufzug in Haus 7 steht \
     bis Freitag still. Ansprechpartnerin ist Frau Aydin, 0123 456789.\n\nIhre Hausverwaltung"),
    ("Rauchmelder", HOUSE, "Prüfung der Rauchmelder", Day(2026, 2, 23), "Liebe Familie Sommerfeld,\n\nam 12. März 2026 \
     zwischen 8 und 10 Uhr kommt der Elektriker und prüft die Rauchmelder. Bitte sorgen Sie dafür, dass alle Zimmer \
     zugänglich sind.\n\nIhre Hausverwaltung"),
    ("Marie Einweihung", "Marie Holm <marie@holm.example>", "Party am Samstag", Day(2024, 9, 10), "Hallo ihr drei,\n\nam 21. \
     September feiern wir unsere neue Wohnung, ab 18 Uhr, Birkenallee 14. Bringt gute Laune und einen Salat mit!\n\nMarie"),
    ("Ben Zelt", "Ben Holm <ben@holm.example>", "Zelt", Day(2025, 6, 4), "Moin Emil,\n\nkann ich euer Zelt über Pfingsten \
     leihen? Ich hole es Freitag nach der Arbeit ab.\n\nBen"),
    ("Schwimmkurs", "Schwimmschule Welle <kurs@welle.example>", "Anmeldung Silberkurs", Day(2025, 1, 7), "Hallo Frau \
     Sommerfeld,\n\nLotte hat einen Platz im Silberkurs, immer mittwochs um 16:30 Uhr, Beginn 5. Februar. Die Gebühr von 96 \
     Euro bitte bar mitbringen.\n\nSchwimmschule Welle"),
    ("Musikschule", "Musikschule Musterstadt <info@musik.example>", "Klavierunterricht", Day(2025, 8, 25), "Liebe Familie \
     Sommerfeld,\n\nder Unterricht bei Frau Kovac beginnt am 9. September und findet dienstags um 15:15 Uhr statt. Ein \
     Instrument können Sie bei uns leihen.\n\nIhre Musikschule"),
    ("Paket", "Paketdienst Pfeil <noreply@pfeil.example>", "Ihre Sendung ist da", Day(2025, 12, 11), "Guten Tag,\n\nIhre \
     Sendung liegt bis zum 18. Dezember im Kiosk am Marktplatz bereit. Bitte bringen Sie einen Ausweis mit.\n\nPaketdienst \
     Pfeil"),
    ("Papa Rente", "Karl Sommerfeld <karl@sommerfeld.example>", "Besuch", Day(2025, 5, 2), "Lieber Emil,\n\nwir kommen am \
     Himmelfahrtstag und bleiben bis Sonntag. Mama bringt Rhabarber mit. Könnt ihr uns um halb drei vom Bahnhof \
     abholen?\n\nPapa"),
    ("Conference", "Paper Industry Forum <office@paperforum.example>", "Your registration", Day(2025, 2, 27), "Dear Ms \
     Sommerfeld,\n\nyou are registered for the Paper Industry Forum in Vienna, 6 and 7 May 2025. Your hotel is the Alte \
     Post, two nights, breakfast included. The invoice went to your employer.\n\nKind regards"),
];

pub fn files() -> Vec<File> {
    let mut files = notes();
    files.extend(tables());
    files.extend(MAILS.map(|(name, from, subject, day, body)| {
        file(
            format!("Mails/{name}.eml"),
            day,
            mail(from, subject, day, body),
        )
    }));
    files
}
