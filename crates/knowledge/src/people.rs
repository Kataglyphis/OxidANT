//! The people an answer names. Only a title tells one: in German every noun begins as a name does.

use std::sync::LazyLock;

use regex::Regex;

// The pattern is fixed; the tests below compile it.
#[allow(clippy::unwrap_used)]
static TITLED: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(concat!(
        r"(?:\b((?i:die|der|den|dem|\w?eine[rn]?|ihre[rn]?|unsere[rn]?))\s+)?",
        r"\b(?:(?:(?:Herrn?|Frau|Mrs?|Ms|Miss|Dr|Prof|Monsieur|Madame|Mme)\b\.?|M\.)\s+)+",
        r"(\p{Lu}[\p{L}'’-]+(?: \p{Lu}[\p{L}'’-]+)*)",
    ))
    .unwrap()
});

/// The names behind a title in `text`, as it writes them.
pub(crate) fn people(text: &str) -> Vec<&str> {
    let titled = TITLED.captures_iter(text);
    // "Hat deine Frau Urlaub?" names nobody.
    let titled = titled.filter(|found| found.get(1).is_none());
    titled
        .filter_map(|found| Some(found.get(2)?.as_str()))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_title_tells_a_name_and_a_noun_behind_a_wife_is_none() {
        for (text, name) in [
            ("Das macht Frau Dr. Quint seit Mai.", "Quint"),
            ("Sie schreibt Herrn Emil Falk.", "Emil Falk"),
            ("Ask Mrs O'Neill for it.", "O'Neill"),
            ("C'est M. Lefèvre qui signe.", "Lefèvre"),
        ] {
            assert_eq!(people(text), [name], "{text}");
        }
        for text in [
            "Deine Frau Urlaub hatte im Mai.",
            "Eine Frau kam mit dem Hund.",
            "Der Herr Direktor kommt.",
            "Das Heft M liegt oben.",
        ] {
            assert_eq!(people(text), Vec::<&str>::new(), "{text}");
        }
    }
}
