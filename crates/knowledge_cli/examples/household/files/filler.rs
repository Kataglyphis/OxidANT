//! The many words around a fact: small print, and pages of manuals. None of these sentences holds a number.

use super::form::Day;

/// A generator of its own: a crate's may give other numbers in its next version.
pub struct Lot(u64);

impl Lot {
    /// The same name draws the same lots.
    pub fn of(name: &str) -> Self {
        // FNV-1a.
        let hash = name.bytes().fold(0xcbf2_9ce4_8422_2325_u64, |hash, byte| {
            (hash ^ u64::from(byte)).wrapping_mul(0x100_0000_01b3)
        });
        Self(hash)
    }

    /// The next number below `end`, by splitmix64.
    pub fn below(&mut self, end: usize) -> usize {
        self.0 = self.0.wrapping_add(0x9e37_79b9_7f4a_7c15);
        let mut mixed = self.0;
        mixed = (mixed ^ (mixed >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        mixed = (mixed ^ (mixed >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        ((mixed ^ (mixed >> 31)) % end as u64) as usize
    }

    /// `count` different sentences, one after the other.
    pub fn sentences(&mut self, from: &[&str], count: usize) -> String {
        let mut left: Vec<&str> = from.to_vec();
        let drawn: Vec<&str> = (0..count.min(from.len()))
            .map(|_| left.swap_remove(self.below(left.len())))
            .collect();
        drawn.join(" ")
    }
}

pub const CLAUSES: &[&str] = &[
    "Änderungen und Ergänzungen bedürfen der Schriftform; mündliche Nebenabreden bestehen nicht.",
    "Sollte eine Bestimmung unwirksam sein, bleibt die Wirksamkeit der übrigen Bestimmungen unberührt.",
    "Mitteilungen gelten als zugegangen, wenn sie an die zuletzt genannte Anschrift gesendet wurden.",
    "Eine Änderung der Anschrift ist unverzüglich mitzuteilen.",
    "Die personenbezogenen Daten werden ausschließlich zur Abwicklung des Vertrags verarbeitet.",
    "Eine Weitergabe an Dritte erfolgt nur, soweit dies gesetzlich vorgeschrieben ist.",
    "Gerichtsstand ist, soweit gesetzlich zulässig, Musterstadt.",
    "Die Aufrechnung ist nur mit unbestrittenen oder rechtskräftig festgestellten Forderungen zulässig.",
    "Beanstandungen sind innerhalb der gesetzlichen Fristen schriftlich zu erheben.",
    "Bei Zahlungsverzug werden Zinsen in gesetzlicher Höhe berechnet.",
    "Der Zugang zu den Anlagen ist den Beauftragten nach vorheriger Ankündigung zu gestatten.",
    "Schäden sind unverzüglich nach ihrer Entdeckung anzuzeigen.",
    "Für höhere Gewalt haftet keine der beiden Seiten.",
    "Die Haftung für leichte Fahrlässigkeit ist auf den typischen, vorhersehbaren Schaden begrenzt.",
    "Die beigefügten Allgemeinen Bedingungen sind Bestandteil dieser Vereinbarung.",
    "Beide Seiten bestätigen mit ihrer Unterschrift, eine Ausfertigung erhalten zu haben.",
    "Abweichende Vereinbarungen gehen den Allgemeinen Bedingungen vor.",
    "Zur Schlichtung von Streitigkeiten kann die zuständige Verbraucherstelle angerufen werden.",
    "Fällt das Ende einer Frist auf einen Feiertag, so verlängert sie sich bis zum nächsten Werktag.",
    "Vollmachten sind auf Verlangen im Original vorzulegen.",
];

pub const HOUSE_CLAUSES: &[&str] = &[
    "Die Räume dürfen nur zu Wohnzwecken benutzt werden.",
    "Der Mieter hat die Räume regelmäßig und ausreichend zu lüften und zu heizen.",
    "Treppenhaus und Flure sind von Gegenständen freizuhalten.",
    "Kleine Reparaturen an Teilen, die häufig benutzt werden, trägt der Mieter bis zur üblichen Höhe.",
    "Bauliche Veränderungen bedürfen der vorherigen Zustimmung des Vermieters.",
    "Der Vermieter darf die Räume nach Anmeldung zu angemessener Tageszeit betreten.",
    "Satellitenschüsseln dürfen nur an der dafür vorgesehenen Stelle angebracht werden.",
    "Der Keller darf nicht zum Lagern feuergefährlicher Stoffe benutzt werden.",
    "Fahrräder sind im dafür vorgesehenen Raum abzustellen.",
    "Der Garten steht allen Hausbewohnern gemeinschaftlich zur Verfügung.",
    "Eine Untervermietung ist nur mit Erlaubnis des Vermieters gestattet.",
    "Schönheitsreparaturen sind fachgerecht auszuführen.",
    "Die Müllbehälter sind sauber zu halten und nach Abfallarten getrennt zu benutzen.",
    "Mehrere Mieter haften als Gesamtschuldner.",
];

pub const MANUAL: &[&str] = &[
    "Lesen Sie diese Anleitung vor dem ersten Gebrauch vollständig und bewahren Sie sie auf.",
    "Das Gerät ist nur für den Gebrauch im Haushalt bestimmt.",
    "Ziehen Sie vor jeder Reinigung den Netzstecker aus der Steckdose.",
    "Benutzen Sie keine scharfen Reinigungsmittel und keine Scheuerschwämme.",
    "Stellen Sie das Gerät auf eine ebene und trockene Fläche.",
    "Kinder dürfen nicht mit dem Gerät spielen.",
    "Lassen Sie Reparaturen nur von einer Fachkraft ausführen.",
    "Ein beschädigtes Netzkabel muss vom Kundendienst ersetzt werden.",
    "Die Garantie beginnt mit dem Kauf; bewahren Sie die Rechnung als Nachweis auf.",
    "Bei unsachgemäßem Gebrauch erlischt jeder Anspruch aus der Garantie.",
    "Wählen Sie mit dem Drehknopf ein Programm und drücken Sie dann die Starttaste.",
    "Ein langer Druck auf die Starttaste bricht das laufende Programm ab.",
    "Nach dem Ende des Programms ertönt ein Signal, das sich in den Einstellungen abschalten lässt.",
    "Der Verbrauch hängt von der Beladung, der Raumtemperatur und dem gewählten Programm ab.",
    "Reinigen Sie den Filter regelmäßig unter fließendem Wasser.",
    "Leuchtet die Anzeige dauerhaft, trennen Sie das Gerät kurz vom Strom.",
    "Verwenden Sie nur Originalzubehör; anderes Zubehör kann das Gerät beschädigen.",
    "Entsorgen Sie die Verpackung nach den Regeln Ihrer Gemeinde.",
    "Altgeräte gehören nicht in den Hausmüll.",
    "Eine Liste der Kundendienste finden Sie auf der letzten Seite.",
    "Halten Sie die Lüftungsschlitze immer frei.",
    "Im Sparprogramm dauert der Vorgang länger, braucht aber weniger Strom und Wasser.",
    "Die Uhrzeit bleibt nach einem Stromausfall einige Minuten gespeichert.",
    "Prüfen Sie nach dem Auspacken, ob alle Teile vorhanden und unbeschädigt sind.",
];

pub const LEASE: &[&str] = &[
    "The Tenant shall keep the interior of the Property in good and clean condition.",
    "The Tenant shall not make any alteration without the prior written consent of the Landlord.",
    "The Landlord may enter the Property at reasonable times after giving notice in writing.",
    "The Tenant shall not cause any nuisance to the occupiers of neighbouring premises.",
    "Rubbish must be placed in the containers provided and on the days set by the Council.",
    "The Tenant is responsible for the supply of electricity and for the television licence.",
    "The Landlord shall keep in repair the structure and the exterior of the Property.",
    "The Tenant shall not assign or sublet the Property or any part of it.",
    "Any notice under this Agreement is served if left at the Property or sent by post.",
    "Windows shall be cleaned as often as necessary.",
    "The Tenant shall report any defect without delay.",
    "This Agreement is governed by the law of England and Wales.",
];

pub const FAMILY: &str = "Nora und Emil Sommerfeld\nAuenweg 7\n12345 Musterstadt";

/// A letter on paper: who writes, to whom, when, about what, and what every letter of a company ends with.
pub fn letter(sender: &str, day: Day, subject: &str, body: &str) -> String {
    let name = sender.split(',').next().unwrap_or(sender);
    format!(
        "{sender}\n\n{FAMILY}\n\nMusterstadt, {}\n\n{subject}\n\nSehr geehrte Familie Sommerfeld,\n\n{body}\n\n\
         Mit freundlichen Grüßen\n{name}\n\n{name} · Sitz der Gesellschaft: Musterstadt · Amtsgericht Musterstadt · \
         Es gelten unsere Allgemeinen Geschäftsbedingungen. Dieses Schreiben wurde maschinell erstellt und ist ohne \
         Unterschrift gültig.",
        day.german()
    )
}
