//! A label with its values: "Teilkasko  88,10 EUR", "Fee: £12", "500 g Mehl". The value of the row beside the asked one is
//! the likeliest slip of a small model.

use crate::carry::{holds, is_same, Line, Statement, Words};
use crate::doubt::Case;
use crate::facts::{facts, Fact};
use crate::words::{content_words, tokens, Term};

/// More words are a sentence.
const LABEL_WORDS: usize = 4;

/// The words of a row without its values; none when `line` is no such row.
pub(crate) fn label_of(line: &str, facts: &[Fact]) -> Vec<Term> {
    const UNITS: &str =
        "eur euro euros chf usd gbp g kg mg ml l cl km m cm mm kwh kw qm stk uhr h prozent percent";
    let mut rest = line.to_string();
    for Fact { range, .. } in facts {
        rest.replace_range(range.clone(), &" ".repeat(range.len()));
    }
    let is_left_out = |word: &str| UNITS.split(' ').any(|unit| unit == word);
    let words = content_words(&rest, &is_left_out);
    let is_row =
        !facts.is_empty() && words.len() <= LABEL_WORDS && !line.ends_with(['.', '!', '?']);
    let words = words.into_iter().filter(|_| is_row);
    words.map(|(term, _)| term).collect()
}

/// Whether a label only says what kind of value follows, as "Summe" and "Datum" do.
fn is_of_all(label: &[Term]) -> bool {
    const KINDS: &str = "sum zusamm ensemble gesamt total betrag preis kosten brutto netto zahl datum tag termin wert \
        stand ergebnis amount price cost due pay date result prix montant somme resultat gebuhr beitrag nummer number \
        numero fee";
    let mut words = label.iter().flat_map(|term| &term.spellings[0]);
    words.any(|word| {
        let mut kinds = KINDS.split_ascii_whitespace();
        kinds.any(|kind| word.starts_with(kind) || word.ends_with(kind))
    })
}

impl Case<'_> {
    /// The source in which a sentence names one row and states the value of another: "Die Teilkasko kostet 312,40 EUR"
    /// from "Haftpflicht 312,40 EUR", with a row for "Teilkasko" beside it.
    pub(crate) fn beside_the_row(&self, said: &[Statement]) -> Option<usize> {
        let whole = self.whole();
        let mut known = facts(&whole);
        let asked = known.len();
        known.extend(said.iter().flat_map(|one| facts(&one.text)));
        said.iter().find_map(|statement| {
            let words = tokens(&format!("{whole} {}", statement.text));
            let mut values = facts(&statement.text);
            values.retain(|value| !known[..asked].iter().any(|own| is_same(value, own)));
            let mut sources = (0..self.sources.len())
                .filter(|at| statement.cited.is_empty() || statement.cited.contains(&(at + 1)));
            sources.find(|at| {
                let lines = &self.sources[*at].lines;
                let mut values = values.iter();
                values.any(|value| is_of_another(value, lines, &words, &known))
            })
        })
    }
}

/// Whether only rows that `words` do not name state `value`, and a row that they do name states another one.
fn is_of_another(value: &Fact, lines: &[Line], words: &Words, known: &[Fact]) -> bool {
    let is_thing = |line: &&Line| !line.label.is_empty() && !is_of_all(&line.label);
    let names = |term: &Term| holds(words, term);
    let is_same_kind = |own: &Fact| {
        std::mem::discriminant(&own.values[0]) == std::mem::discriminant(&value.values[0])
    };
    let is_known = |own: &Fact| known.iter().any(|fact| is_same(fact, own));
    let mut holders = lines.iter().filter(|line| line.states(value)).peekable();
    let mut named = lines.iter().filter(is_thing);
    holders.peek().is_some()
        && holders.all(|line| is_thing(&line) && !line.label.iter().any(names))
        && named.any(|line| {
            let mut facts = line.facts.iter();
            line.label.iter().all(names) && facts.all(|own| is_same_kind(own) && !is_known(own))
        })
}
