//! Words for the same thing in the papers of a household, an office or a club, in German, English and French: a question
//! about the insurance has to meet "Versicherung.pdf". No words that only have to do with each other, for a count goes by them.

use std::collections::{HashMap, HashSet};
use std::sync::LazyLock;

use crate::words::{singular, ENDINGS};

/// One thing a line, its names folded as the index has them; "_" joins the words of one name.
const SAME: &str = "
rechnung invoice bill facture
quittung kassenbon receipt recu
vertrag contract agreement contrat
kundigung cancellation termination resiliation
kundigungsfrist notice_period period_of_notice preavis
mahnung zahlungserinnerung reminder rappel
angebot kostenvoranschlag quote quotation estimate devis
bestellung order commande
bescheid assessment avis
antrag application demande
formular form formulaire
vollmacht power_of_attorney procuration
urkunde certificate certificat
geburtsurkunde birth_certificate acte_de_naissance
heiratsurkunde marriage_certificate acte_de_mariage
testament will_and_testament
brief schreiben letter lettre courrier
protokoll minutes proces_verbal
anleitung bedienungsanleitung handbuch manual instructions mode_d_emploi notice_d_utilisation
garantie gewahrleistung warranty guarantee
rezept recipe recette
rezept verordnung prescription ordonnance
gehalt lohn gehaltsabrechnung lohnabrechnung verdienstabrechnung entgeltabrechnung payslip pay_slip salary wage paycheck salaire bulletin_de_paie fiche_de_paie
steuer tax taxes impot
steuerbescheid tax_assessment tax_notice avis_d_imposition
steuererklarung tax_return declaration_d_impots declaration_de_revenus
miete rent loyer
mieterhohung rent_increase augmentation_de_loyer
mietvertrag lease rental_agreement tenancy_agreement bail
nebenkosten betriebskosten service_charge utilities charges_locatives
kaution deposit caution
vermieter hausverwaltung landlord property_management bailleur proprietaire
mieter tenant locataire
konto bank_account account compte
kontoauszug bank_statement account_statement releve_de_compte
kredit darlehen loan credit emprunt
beitrag fee dues cotisation
spende donation
rente pension retraite
ausgaben expenses spending depenses
einnahmen income revenue recettes
erstattung ruckerstattung refund remboursement
versicherung insurance assurance
kfz_versicherung autoversicherung kraftfahrtversicherung car_insurance assurance_auto assurance_voiture
haftpflicht haftpflichtversicherung liability_insurance responsabilite_civile
hausrat hausratversicherung household_insurance home_insurance contents_insurance assurance_habitation
krankenkasse krankenversicherung health_insurance assurance_maladie
berufsunfahigkeit berufsunfahigkeitsversicherung disability_insurance assurance_invalidite
lebensversicherung life_insurance assurance_vie
reiseversicherung travel_insurance assurance_voyage
wohnung apartment flat appartement
haus house maison
schlussel key cle
strom electricity electricite
stromrechnung electricity_bill power_bill facture_d_electricite
stromvertrag electricity_contract power_contract contrat_d_electricite
wasser water eau
wasserrechnung wasserabrechnung water_bill facture_d_eau
heizung heating chauffage
mull garbage rubbish trash dechets
telefon telephone phone
handy mobile_phone cell_phone smartphone
aufzug fahrstuhl elevator lift ascenseur
rauchmelder smoke_detector smoke_alarm detecteur_de_fumee
keller basement cellar
garten garden jardin
mobel furniture meubles
waschmaschine washing_machine washer lave_linge machine_a_laver
spulmaschine geschirrspuler dishwasher lave_vaisselle
trockner waschetrockner tumble_dryer dryer seche_linge
kuhlschrank fridge refrigerator refrigerateur
backofen ofen oven
staubsauger vacuum_cleaner hoover aspirateur
drucker printer imprimante
kaffeemaschine kaffeevollautomat coffee_machine machine_a_cafe
fernseher television tv televiseur
auto wagen pkw kfz fahrzeug car vehicle voiture
werkstatt garage repair_shop
tuv hauptuntersuchung vehicle_inspection controle_technique
fahrrad bicycle bike velo
fuhrerschein driving_licence driving_license driver_s_license permis_de_conduire
reifen tyres tires pneus
arzt doctor medecin
zahnarzt dentist dentiste
tierarzt vet veterinarian veterinaire
krankenhaus klinik hospital hopital
impfung vaccination immunization vaccin
impfpass impfausweis vaccination_card vaccination_record vaccination_certificate carnet_de_vaccination
brille glasses spectacles lunettes
medikament medicine medication medicament
schule school ecole
klassenfahrt class_trip school_trip voyage_scolaire
schulzeugnis zeugnis report_card school_report bulletin_scolaire
arbeitszeugnis reference_letter letter_of_reference lettre_de_recommandation
stundenplan timetable class_schedule emploi_du_temps
elternabend parents_evening reunion_de_parents
lehrer teacher professeur enseignant
arbeitsvertrag employment_contract work_contract contrat_de_travail
bewerbung job_application candidature
lebenslauf cv resume curriculum_vitae
urlaub ferien vacation holiday vacances
reise trip journey voyage
ferienhaus ferienwohnung holiday_home holiday_house vacation_home maison_de_vacances
flug flight vol
fahrkarte ticket billet
mietwagen leihwagen rental_car hire_car voiture_de_location
fahre ferry
reisepass passport passeport
personalausweis id_card identity_card carte_d_identite
gepack luggage baggage bagages
geburtstag birthday anniversaire
hochzeit wedding
geschenk gift cadeau
katze cat
hund dog chien
kuchen cake gateau
foto photo picture
verein club association
mitglied member membre
versammlung mitgliederversammlung assembly general_meeting assemblee
sitzung meeting reunion
boot boat bateau
training entrainement
konzert concert
";
/// The longest name has so many words.
pub(crate) const MOST_WORDS: usize = 4;
/// To a shorter name only an "s" is added, else "car" would be meant by "care".
const INFLECTED_CHARS: usize = 4;

type Name = Vec<String>;

/// Lines of names for one thing, and in which of them each name stands.
struct Table {
    lines: Vec<&'static str>,
    names: HashMap<String, Vec<usize>>,
}

static PAPERS: LazyLock<Table> = LazyLock::new(|| Table::of(SAME));
/// Everyday things, for a word the files do not know. Its names are looser, so no count goes by them. A "*" stands
/// behind a German one that may begin a longer word, as in "Strandkorb". One behind a "~" is only understood and never looked
/// for: in another language it is a common word for something else.
static EVERYDAY: LazyLock<Table> = LazyLock::new(|| Table::of(include_str!("everyday.txt")));

impl Table {
    fn of(text: &'static str) -> Self {
        let lines: Vec<&str> = text.trim().lines().collect();
        let mut names: HashMap<String, Vec<usize>> = HashMap::new();
        for (at, line) in lines.iter().enumerate() {
            for name in line.split(' ') {
                let name = name.trim_matches(['~', '*']).replace('_', " ");
                names.entry(name).or_default().push(at);
            }
        }
        Self { lines, names }
    }

    /// The lines of the name `words` are, or are a form of: "rechnungen" is "rechnung".
    fn lines_of(&self, words: &str) -> Option<Vec<usize>> {
        if let Some(lines) = self.names.get(words) {
            let mut lines = lines.clone();
            // "Recettes" is income, and also more than one "recette".
            if let Some(more) = words.strip_suffix('s').and_then(|one| self.names.get(one)) {
                lines.extend(more);
            }
            return Some(lines);
        }
        let ends = ENDINGS
            .iter()
            .filter_map(|end| Some((end, words.strip_suffix(end)?)));
        if let Some(lines) = singular(words).and_then(|one| self.names.get(&one)) {
            return Some(lines.clone());
        }
        // The longest one: "renten" are more of a "rente" and no form of "rent".
        ends.filter(|(end, name)| name.len() >= INFLECTED_CHARS || **end == "s")
            .filter_map(|(_, name)| Some((name.len(), self.names.get(name)?)))
            .max_by_key(|(length, _)| *length)
            .map(|(_, lines)| lines.clone())
    }

    /// The other names of what is called `own`, and which of them may begin a longer word.
    fn others(&self, own: &str) -> Option<Vec<(Name, bool)>> {
        let found = self.lines_of(own)?;
        let mut seen = HashSet::from([own.to_string()]);
        let all = self.lines.iter().enumerate();
        let all = all.filter(|(at, _)| found.contains(at));
        let names = all
            .flat_map(|(_, line)| line.split(' '))
            .filter(|name| !name.starts_with('~'))
            .map(|name| {
                (
                    name.trim_end_matches('*').replace('_', " "),
                    name.ends_with('*'),
                )
            });
        let others = names.filter(|(name, _)| seen.insert(name.clone()));
        let others = others.map(|(name, goes_on)| {
            let words = name.split(' ').map(str::to_string).collect();
            (words, goes_on)
        });
        Some(others.collect())
    }
}

/// The other names of what `words` begin with, and how many of them that takes. The longest name counts, so that a
/// "class trip" is no trip.
pub(crate) fn of(words: &[&str]) -> Option<(usize, Vec<Name>)> {
    let mut counts = (1..=MOST_WORDS.min(words.len())).rev();
    counts.find_map(|count| {
        let others = PAPERS.others(&words[..count].join(" "))?;
        Some((count, others.into_iter().map(|(name, _)| name).collect()))
    })
}

/// The names an everyday thing has beside `own`, for a search that knows no file with it, and which of them may begin a longer
/// word.
pub(crate) fn everyday(own: &str) -> Option<Vec<(Name, bool)>> {
    EVERYDAY.others(own)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::words::fold;

    fn others(words: &str) -> Option<(usize, Vec<String>)> {
        let words: Vec<&str> = words.split(' ').collect();
        let (count, names) = of(&words)?;
        Some((count, names.iter().map(|name| name.join(" ")).collect()))
    }

    #[test]
    fn a_thing_has_a_name_in_every_language_and_form() {
        let (count, names) = others("invoices from may").unwrap();
        assert_eq!(count, 1);
        assert!(names.contains(&"rechnung".into()) && names.contains(&"facture".into()));
        for (words, wanted) in [
            ("vertrage", "contract"),
            ("bills", "rechnung"),
            ("autos", "car"),
            ("renten", "pension"),
            ("rent", "miete"),
            ("warranties", "garantie"),
            ("zeugnisse", "report card"),
        ] {
            assert!(others(words).unwrap().1.contains(&wanted.into()), "{words}");
        }
        assert!(!others("renten").unwrap().1.contains(&"miete".into()));
        let recettes = others("recettes").unwrap().1;
        assert!(recettes.contains(&"income".into()) && recettes.contains(&"rezept".into()));
        assert!(!others("rente").unwrap().1.contains(&"miete".into()));
        assert_eq!(others("care"), None);
        assert_eq!(others("tulpe"), None);
    }

    #[test]
    fn a_loose_name_is_no_common_word_of_another_language() {
        let names = |own: &str| -> Vec<(String, bool)> {
            let names = everyday(own).unwrap().into_iter();
            names
                .map(|(name, goes_on)| (name.join(" "), goes_on))
                .collect()
        };
        let child = names("child");
        assert!(
            child.contains(&("kinder".into(), true)) && child.contains(&("enfant".into(), false))
        );
        // "Kind regards" stand below every letter.
        assert!(child.iter().all(|(name, _)| name != "kind"));
        assert!(names("kind").contains(&("child".into(), false)));
        assert!(names("autumn").contains(&("herbst".into(), true)));
    }

    #[test]
    fn a_name_of_two_words_is_one_thing() {
        let (count, names) = others("class trips to kiel").unwrap();
        assert_eq!((count, names[0].as_str()), (2, "klassenfahrt"));
        assert!(!names.contains(&"reise".into()));
    }

    #[test]
    fn every_name_is_written_as_the_index_has_it() {
        for line in PAPERS.lines.iter().chain(&EVERYDAY.lines) {
            assert_eq!(*line, fold(line));
            assert!(
                line.split(' ').count() >= 2 && !line.contains("  "),
                "{line}"
            );
            assert!(
                line.split(' ')
                    .all(|name| name.split('_').count() <= MOST_WORDS),
                "{line}"
            );
        }
    }
}
