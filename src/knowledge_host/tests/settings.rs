//! Two changes at the same time: both count, and no folder comes in twice.

use std::cell::Cell;

use super::*;

#[test]
fn a_new_name_undoes_no_choice_made_at_the_same_moment() {
    let lab = with_letter();
    lab.write("a/privat/1.txt", "Tagebuch vom Montag");
    let id = lab.host.knowledge.sources().unwrap()[0].id;
    let is_first = Cell::new(true);
    let renamed = lab.host.change_source(id, |source| {
        if is_first.replace(false) {
            let chosen = lab.host.approve(id, &["privat".into()], &[]);
            chosen.unwrap();
        }
        source.name = "Neu".into();
    });
    renamed.unwrap();
    let source = lab.host.source(id).unwrap();
    assert_eq!((source.name.as_str(), source.approved), ("Neu", true));
    assert_eq!(source.skip, ["privat"], "it would be read after all");
}

#[test]
fn a_folder_that_is_added_twice_at_once_comes_in_once() {
    let lab = Lab::new();
    lab.write("a/b/1.txt", "eins");
    lab.gate.lists.store(0, Ordering::SeqCst);
    let add = |folder: &str, name: &str| {
        let source = NewSource {
            root: lab.dir.path().join(folder).to_str().unwrap().into(),
            name: name.into(),
            ..NewSource::default()
        };
        let host = lab.host.clone();
        std::thread::spawn(move || host.put_source(&source))
    };
    let adding = [add("a", "eins"), add("a", "zwei"), add("a/b", "drei")];
    // Each of them has seen that there is no source yet.
    wait_until(|| lab.gate.asleep.load(Ordering::SeqCst) == adding.len());
    lab.gate.lists.store(usize::MAX, Ordering::SeqCst);
    let added = adding.map(|add| add.join().unwrap());
    let ids: Vec<u32> = added.iter().flatten().copied().collect();
    assert_eq!(ids.len(), 1, "{added:?}");
    let refused = KnowledgeFailure {
        source: Some(ids[0]),
        ..refused(KnowledgeFailureKind::SourceOverlaps)
    };
    let others = added.into_iter().filter_map(Result::err);
    assert!(others.eq([refused.clone(), refused]));
    assert_eq!(lab.host.knowledge.sources().unwrap().len(), 1);
}
