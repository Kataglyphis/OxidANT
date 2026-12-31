//! The adapter list both renderers show, and the one rule that finds a saved choice in it again. Identical cards share
//! a label and a driver may list them in another order next time, so one of them is saved by its id.

/// One adapter as the rows and the choice read it.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ListedAdapter {
    /// The card and its API, `NVIDIA GeForce RTX 4090 (Vulkan)`, which identical cards share.
    pub label: String,
    /// What stays with the card in any order, its PCI bus id `0000:41:00.0`; empty where the driver tells none.
    pub id: String,
    /// The renderer can run on it; no other is ever chosen.
    pub usable: bool,
    /// Of the kind asked for, as by the C++ engine's `--gpu`, which counts only where no name decides.
    pub asked_kind: bool,
    /// Lower is preferred.
    pub rank: u32,
}

/// An adapter's row in the editor, and what a restart on it passes to `--adapter`.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct AdapterRow {
    /// The label, with ` #1`, ` #2`, ... on identical cards in the order listed.
    pub entry: String,
    /// The entry; for one of several identical cards its label and its id, `<label> [0000:41:00.0]`.
    pub saved: String,
}

/// The adapter to run on.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Choice {
    pub index: usize,
    /// A name was asked for and no usable adapter matched it.
    pub unmatched_request: bool,
    /// The named one of several identical cards is gone or unusable, and this one has its label.
    pub stand_in: bool,
}

/// Each adapter's row, in the order listed.
pub fn rows(adapters: &[ListedAdapter]) -> Vec<AdapterRow> {
    adapters
        .iter()
        .enumerate()
        .map(|(index, adapter)| {
            if twins(adapters, adapter).count() < 2 {
                return AdapterRow {
                    entry: adapter.label.clone(),
                    saved: adapter.label.clone(),
                };
            }
            let nth = twins(&adapters[..=index], adapter).count();
            let entry = format!("{} #{nth}", adapter.label);
            // wgpu looks a Direct3D 12 card's id up by its model, so identical ones may all have the first one's.
            let holders = twins(adapters, adapter).filter(|twin| twin.id == adapter.id);
            let saved = if !adapter.id.is_empty() && holders.count() == 1 {
                with_id(adapter)
            } else {
                entry.clone()
            };
            AdapterRow { entry, saved }
        })
        .collect()
}

/// The usable adapter `name` names, else the best one, the first listed of equals; `None` when none is usable.
///
/// Case never counts. A whole entry, saved name or id goes first, then a part of an entry, then the label of an
/// identical card that is gone. Without a match the kind asked for goes before the rank.
pub fn choose(adapters: &[ListedAdapter], name: Option<&str>) -> Option<Choice> {
    let rows = rows(adapters);
    let best = |fits: &dyn Fn(&ListedAdapter, &AdapterRow) -> bool| {
        adapters
            .iter()
            .zip(&rows)
            .enumerate()
            .filter(|(_, (adapter, row))| adapter.usable && fits(adapter, row))
            .min_by_key(|(_, (adapter, _))| adapter.rank)
            .map(|(index, _)| index)
    };
    if let Some(name) = name {
        let wanted = name.trim().to_lowercase();
        let named = best(&|adapter, row| is_named(adapter, row, &wanted))
            .or_else(|| best(&|_, row| row.entry.to_lowercase().contains(&wanted)));
        if let Some(index) = named {
            return Some(Choice {
                index,
                ..Choice::default()
            });
        }
        let label = twin_label(&wanted);
        if let Some(index) =
            best(&|adapter, _| Some(adapter.label.to_lowercase().as_str()) == label)
        {
            return Some(Choice {
                index,
                stand_in: true,
                ..Choice::default()
            });
        }
    }
    best(&|adapter, _| adapter.asked_kind)
        .or_else(|| best(&|_, _| true))
        .map(|index| Choice {
            index,
            unmatched_request: name.is_some(),
            ..Choice::default()
        })
}

/// The adapters with `adapter`'s label, itself among them.
fn twins<'a>(
    adapters: &'a [ListedAdapter],
    adapter: &'a ListedAdapter,
) -> impl Iterator<Item = &'a ListedAdapter> {
    adapters
        .iter()
        .filter(move |other| other.label == adapter.label)
}

fn with_id(adapter: &ListedAdapter) -> String {
    format!("{} [{}]", adapter.label, adapter.id)
}

/// Whether `wanted`, in lower case, is the adapter's whole entry, its saved name or its id.
fn is_named(adapter: &ListedAdapter, row: &AdapterRow, wanted: &str) -> bool {
    let is = |text: &str| text.to_lowercase() == wanted;
    is(&row.entry) || (!adapter.id.is_empty() && (is(&adapter.id) || is(&with_id(adapter))))
}

/// The label in the saved name of one of several identical cards, `<label> #<n>` or `<label> [<id>]`.
fn twin_label(saved: &str) -> Option<&str> {
    let (label, mark) = saved.rsplit_once(' ')?;
    let number = mark.strip_prefix('#').unwrap_or_default();
    let numbered = !number.is_empty() && number.bytes().all(|digit| digit.is_ascii_digit());
    (numbered || (mark.starts_with('[') && mark.ends_with(']'))).then_some(label)
}

#[cfg(test)]
mod tests {
    use super::*;

    const CARD: &str = "NVIDIA GeForce RTX 4090 (Vulkan)";
    const LEFT: &str = "0000:01:00.0";
    const RIGHT: &str = "0000:41:00.0";

    fn adapter(label: &str, id: &str, rank: u32) -> ListedAdapter {
        ListedAdapter {
            label: label.to_owned(),
            id: id.to_owned(),
            usable: true,
            asked_kind: true,
            rank,
        }
    }

    /// An integrated GPU and two identical cards, the left one listed first.
    fn twins() -> Vec<ListedAdapter> {
        vec![
            adapter("Intel(R) UHD Graphics (Vulkan)", "0000:00:02.0", 1),
            adapter(CARD, LEFT, 0),
            adapter(CARD, RIGHT, 0),
        ]
    }

    fn entries(adapters: &[ListedAdapter]) -> Vec<String> {
        rows(adapters).into_iter().map(|row| row.entry).collect()
    }

    fn saved(adapters: &[ListedAdapter]) -> Vec<String> {
        rows(adapters).into_iter().map(|row| row.saved).collect()
    }

    /// The id of the adapter `name` chooses, which must match as it is.
    fn chosen_id<'a>(adapters: &'a [ListedAdapter], name: &str) -> &'a str {
        let choice = choose(adapters, Some(name)).unwrap();
        assert!(!choice.unmatched_request && !choice.stand_in, "{name}");
        &adapters[choice.index].id
    }

    #[test]
    fn identical_cards_read_as_numbers_and_are_saved_by_their_id() {
        let adapters = twins();
        let numbered = [1, 2].map(|n| format!("{CARD} #{n}"));
        assert_eq!(entries(&adapters)[1..], numbered);
        assert_eq!(
            saved(&adapters),
            [
                "Intel(R) UHD Graphics (Vulkan)".to_owned(),
                format!("{CARD} [{LEFT}]"),
                format!("{CARD} [{RIGHT}]"),
            ],
            "a card of its own keeps its readable name"
        );
    }

    #[test]
    fn a_saved_twin_is_the_same_card_when_the_driver_lists_them_the_other_way_round() {
        let before = twins();
        let mut after = twins();
        after.swap(1, 2);
        for (adapter, name) in before.iter().zip(saved(&before)) {
            assert_eq!(chosen_id(&before, &name), adapter.id, "{name}");
            assert_eq!(chosen_id(&after, &name), adapter.id, "{name}, reordered");
            assert_eq!(chosen_id(&after, &name.to_uppercase()), adapter.id);
        }
        assert_eq!(chosen_id(&after, " 0000:41:00.0 "), RIGHT, "the id alone");
    }

    #[test]
    fn a_saved_twin_is_still_found_once_its_twin_is_gone() {
        let mut alone = twins();
        let name = saved(&alone).remove(2);
        alone.remove(1);
        assert_eq!(entries(&alone)[1], CARD, "nothing left to tell apart");
        assert_eq!(chosen_id(&alone, &name), RIGHT);
    }

    #[test]
    fn a_card_that_is_gone_is_stood_in_for_by_its_twin_else_by_the_best_card() {
        let mut adapters = twins();
        let by_id = saved(&adapters).remove(2);
        let by_number = entries(&adapters).remove(2);
        adapters.remove(2);
        for name in [&by_id, &by_number] {
            let twin = Choice {
                index: 1,
                unmatched_request: false,
                stand_in: true,
            };
            assert_eq!(choose(&adapters, Some(name)), Some(twin), "{name}");
        }
        adapters[1] = adapter("AMD Radeon RX 9070 XT (Vulkan)", LEFT, 0);
        for name in [&by_id, &by_number] {
            let best = Choice {
                index: 1,
                unmatched_request: true,
                stand_in: false,
            };
            assert_eq!(choose(&adapters, Some(name)), Some(best), "{name}");
        }
    }

    #[test]
    fn a_twin_the_renderer_cannot_use_is_stood_in_for_too() {
        let mut adapters = twins();
        adapters[2].usable = false;
        let choice = choose(&adapters, Some(&saved(&adapters)[2])).unwrap();
        assert_eq!((choice.index, choice.stand_in), (1, true));
    }

    #[test]
    fn an_old_saved_number_counts_in_the_order_listed() {
        let adapters = twins();
        assert_eq!(chosen_id(&adapters, &format!("{CARD} #1")), LEFT);
        assert_eq!(chosen_id(&adapters, &format!("{CARD} #2")), RIGHT);
        // Only a number or an id marks a twin: this name is another card's.
        let choice = choose(&adapters, Some(&format!("{CARD} Ti"))).unwrap();
        assert!(choice.unmatched_request);
        assert!(choose(&adapters, Some("4090 #")).unwrap().unmatched_request);
    }

    #[test]
    fn a_twin_without_an_id_of_its_own_is_saved_by_its_number() {
        let mut adapters = twins();
        adapters[1].id.clear();
        assert_eq!(
            saved(&adapters)[1..],
            [format!("{CARD} #1"), format!("{CARD} [{RIGHT}]")]
        );
        adapters[2].id.clear();
        assert_eq!(saved(&adapters), entries(&adapters), "no driver told an id");
        for card in &mut adapters[1..] {
            card.id = LEFT.to_owned();
        }
        assert_eq!(saved(&adapters), entries(&adapters), "one id for both");
        for (index, name) in saved(&adapters).iter().enumerate() {
            assert_eq!(choose(&adapters, Some(name)).unwrap().index, index);
        }
    }

    /// A restart names a whole entry, which another card's label may contain and the rank prefer.
    #[test]
    fn a_whole_entry_goes_before_a_better_card_whose_label_contains_it() {
        let adapters = [
            adapter("AMD Radeon Graphics (Vulkan)", "", 0),
            adapter("Radeon Graphics (Vulkan)", "", 1),
        ];
        let pick = |name| choose(&adapters, Some(name)).unwrap().index;
        assert_eq!(pick("Radeon Graphics (Vulkan)"), 1, "the whole entry");
        assert_eq!(pick("radeon graphics"), 0, "a part of both goes by rank");
    }

    #[test]
    fn without_a_name_the_kind_asked_for_goes_before_the_rank() {
        let mut adapters = twins();
        assert_eq!(choose(&adapters, None).unwrap().index, 1);
        for card in &mut adapters[1..] {
            card.asked_kind = false;
        }
        assert_eq!(choose(&adapters, None).unwrap().index, 0);
        assert_eq!(chosen_id(&adapters, "4090"), LEFT, "a name goes first");
        let unmatched = choose(&adapters, Some("radeon")).unwrap();
        assert_eq!((unmatched.index, unmatched.unmatched_request), (0, true));
        adapters[0].asked_kind = false;
        assert_eq!(choose(&adapters, None).unwrap().index, 1, "none is of it");
        for card in &mut adapters {
            card.usable = false;
        }
        assert_eq!(choose(&adapters, Some("4090")), None);
        assert_eq!(choose(&[], None), None);
    }
}
