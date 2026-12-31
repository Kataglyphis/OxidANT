//! The crate's types as the flat ones Dart sees. No failure takes a name or a text along.

use std::ops::Range;

use kataglyphis_knowledge::{
    Evidence, FileRef, Folder, Found, Held, Kind, KnowledgeError, Meaning, Place, SourceStatus,
    State, StateCount, Step, StepKind, Unread, UnreadCount, Unsure, Why,
};
use kataglyphis_text::FinishReason;

use crate::api::knowledge::{
    KnowledgeCount, KnowledgeDoubt, KnowledgeDoubtKind, KnowledgeEvent, KnowledgeEventKind,
    KnowledgeEvidence, KnowledgeFailure, KnowledgeFailureKind, KnowledgeFile, KnowledgeFileKind,
    KnowledgeFileState, KnowledgeFolder, KnowledgeFound, KnowledgeMark, KnowledgeMeaning,
    KnowledgeMeaningState, KnowledgePlace, KnowledgeSource, KnowledgeStep, KnowledgeStepKind,
    KnowledgeUnread, KnowledgeUnreadReason, KnowledgeUnsure, KnowledgeUnsureReason,
};
use crate::api::text::{text_failure, TextFinishReason};

/// Dart reads a `u32` as its own `int` on every target; nobody has four thousand million files.
pub(super) fn count(number: u64) -> u32 {
    u32::try_from(number).unwrap_or(u32::MAX)
}

/// A refusal the kind says everything about.
pub(super) fn refused(kind: KnowledgeFailureKind) -> KnowledgeFailure {
    KnowledgeFailure {
        kind,
        source: None,
        text: None,
        http_status: None,
    }
}

pub(super) fn failure(e: &KnowledgeError) -> KnowledgeFailure {
    use KnowledgeFailureKind as K;
    refused(match e {
        KnowledgeError::IndexBusy => K::IndexBusy,
        KnowledgeError::IndexUnusable(_) => K::IndexUnusable,
        KnowledgeError::IndexInsideSource => K::IndexInsideSource,
        KnowledgeError::IndexOnNetwork => K::IndexOnNetwork,
        KnowledgeError::SourceMissing(_) => K::FolderMissing,
        KnowledgeError::SourceOverlaps(_) => K::SourceOverlaps,
        KnowledgeError::NameTaken(_) => K::NameTaken,
        KnowledgeError::NoSuchSource(_) => K::NoSuchSource,
        KnowledgeError::NoSuchFile(_) => K::NoSuchFile,
        KnowledgeError::SourceChanged => K::SourceChanged,
        KnowledgeError::DiskFull => K::DiskFull,
        KnowledgeError::Storage(_) => K::Storage,
        KnowledgeError::NotThisComputer(_) => K::NotThisComputer,
        KnowledgeError::NoMeaning => K::NoMeaning,
        KnowledgeError::OtherMeaning(_) | KnowledgeError::MeaningChanged(_) => K::MeaningChanged,
        KnowledgeError::MeaningFails(_) => K::MeaningFails,
        KnowledgeError::NothingUnderstood => K::NothingUnderstood,
        KnowledgeError::NothingFits => K::NothingFits,
        // Only the program `knowledge` measures and writes files.
        KnowledgeError::BadQuestions(_) | KnowledgeError::InsideSource(_) => K::Internal,
        KnowledgeError::Model(e) => {
            let model = text_failure(e);
            return KnowledgeFailure {
                text: Some(model.kind),
                http_status: model.http_status,
                ..refused(K::Model)
            };
        }
    })
}

fn kind(kind: Kind) -> KnowledgeFileKind {
    match kind {
        Kind::Pdf => KnowledgeFileKind::Pdf,
        Kind::Office => KnowledgeFileKind::Office,
        Kind::Text => KnowledgeFileKind::Text,
        Kind::Mail => KnowledgeFileKind::Mail,
        Kind::Book => KnowledgeFileKind::Book,
        Kind::Data => KnowledgeFileKind::Data,
        Kind::Photo => KnowledgeFileKind::Photo,
        Kind::Sound => KnowledgeFileKind::Sound,
        Kind::Film => KnowledgeFileKind::Film,
        Kind::Other => KnowledgeFileKind::Other,
    }
}

fn state(state: State) -> KnowledgeFileState {
    match state {
        State::Waiting => KnowledgeFileState::Waiting,
        State::Read => KnowledgeFileState::Read,
        State::Empty => KnowledgeFileState::Empty,
        State::Scan => KnowledgeFileState::Scan,
        State::Later => KnowledgeFileState::Later,
        State::Unsupported => KnowledgeFileState::Unsupported,
        State::TooLarge => KnowledgeFileState::TooLarge,
        State::Locked => KnowledgeFileState::Locked,
        // The crate names no file that is missing or gone.
        State::Error | State::Missing | State::Gone => KnowledgeFileState::Error,
    }
}

fn doubt(held: &Held) -> KnowledgeDoubt {
    let (kind, missing, known) = match held {
        Held::NothingFound => (KnowledgeDoubtKind::NothingFound, 0, 0),
        Held::ManyMissing { missing, known } => (KnowledgeDoubtKind::ManyMissing, *missing, *known),
        Held::Stopped => (KnowledgeDoubtKind::Stopped, 0, 0),
    };
    KnowledgeDoubt {
        kind,
        missing: count(missing),
        known: count(known),
    }
}

pub(super) fn source(status: SourceStatus) -> KnowledgeSource {
    let counts = status
        .counts
        .into_iter()
        .map(|c: StateCount| KnowledgeCount {
            kind: kind(c.kind),
            state: state(c.state),
            files: count(c.files),
            bytes: c.bytes,
        });
    let source = status.source;
    KnowledgeSource {
        id: source.id,
        name: source.name,
        root: source.root,
        skip: source.skip,
        apart: source.apart,
        approved: source.approved,
        looked_at_ms: source.looked_at.map(|seconds| seconds as f64 * 1_000.0),
        crowded: source.crowded,
        doubt: source.held.as_ref().map(doubt),
        counts: counts.collect(),
    }
}

pub(super) fn folder(folder: Folder) -> KnowledgeFolder {
    KnowledgeFolder {
        path: folder.path,
        files: count(folder.files),
        documents: count(folder.documents),
        bytes: folder.bytes,
    }
}

/// Every reason with its flat twin.
const REASONS: [(Unread, KnowledgeUnreadReason); 12] = [
    (Unread::Waiting, KnowledgeUnreadReason::Waiting),
    (Unread::Empty, KnowledgeUnreadReason::Empty),
    (Unread::Scan, KnowledgeUnreadReason::Scan),
    (Unread::SomePages, KnowledgeUnreadReason::SomePages),
    (Unread::Later, KnowledgeUnreadReason::Later),
    (Unread::Unsupported, KnowledgeUnreadReason::Unsupported),
    (Unread::TooLarge, KnowledgeUnreadReason::TooLarge),
    (Unread::Locked, KnowledgeUnreadReason::Locked),
    (Unread::TooSlow, KnowledgeUnreadReason::TooSlow),
    (Unread::Denied, KnowledgeUnreadReason::Denied),
    (Unread::Crashed, KnowledgeUnreadReason::Crashed),
    (Unread::Broken, KnowledgeUnreadReason::Broken),
];

pub(super) fn why(reason: KnowledgeUnreadReason) -> Unread {
    let pair = REASONS.iter().find(|(_, flat)| *flat == reason);
    pair.map_or(Unread::Broken, |(why, _)| *why)
}

pub(super) fn unread(unread: UnreadCount) -> KnowledgeUnread {
    let pair = REASONS.iter().find(|(why, _)| *why == unread.why);
    KnowledgeUnread {
        reason: pair.map_or(KnowledgeUnreadReason::Broken, |(_, flat)| *flat),
        kind: kind(unread.kind),
        files: count(unread.files),
        bytes: unread.bytes,
    }
}

pub(super) fn file(file: FileRef) -> KnowledgeFile {
    KnowledgeFile {
        id: file.id,
        source: file.source,
        path: file.path,
        // Every path came out of the index as text.
        full_path: file.full_path.to_string_lossy().into_owned(),
        kind: kind(file.kind),
        state: state(file.state),
        bytes: file.size,
        modified_ms: file.mtime_ns as f64 / 1e6,
        may_open: file.may_open,
    }
}

fn place(place: Place) -> KnowledgePlace {
    KnowledgePlace {
        file: file(place.file),
        page: place.page,
        // A number beyond this leads to no page, never to a wrong one.
        content: u32::try_from(place.content).unwrap_or(0),
        passage: u32::try_from(place.passage).unwrap_or(0),
        excerpt: place.excerpt,
        also: place.also,
    }
}

fn step(step: Step) -> KnowledgeStep {
    KnowledgeStep {
        kind: match step.kind {
            StepKind::Search => KnowledgeStepKind::Search,
            StepKind::Count => KnowledgeStepKind::Count,
            StepKind::List => KnowledgeStepKind::List,
            StepKind::Newest => KnowledgeStepKind::Newest,
            StepKind::Oldest => KnowledgeStepKind::Oldest,
            StepKind::ReadOn => KnowledgeStepKind::ReadOn,
        },
        about: step.about,
        files: step.files,
        place: step.place,
    }
}

pub(super) fn found(found: Found, preliminary: bool) -> KnowledgeFound {
    KnowledgeFound {
        places: found.places.into_iter().map(place).collect(),
        by_name: found.by_name.into_iter().map(file).collect(),
        withheld: found.withheld.into_iter().map(file).collect(),
        words_only: found.words_only.as_ref().map(failure),
        preliminary,
        steps: found.steps.into_iter().map(step).collect(),
        unread: found.unread.into_iter().map(file).collect(),
        counted: found.counted,
    }
}

pub(super) fn meaning(meaning: Meaning) -> KnowledgeMeaning {
    let failed: u64 = meaning.failed.values().sum();
    let state = match (&meaning.asked, &meaning.model) {
        (None, _) => KnowledgeMeaningState::Off,
        (Some(asked), Some(model)) if asked != model => KnowledgeMeaningState::OtherModel,
        (Some(_), Some(_)) if meaning.understood + failed >= meaning.passages => {
            KnowledgeMeaningState::Ready
        }
        _ => KnowledgeMeaningState::Making,
    };
    KnowledgeMeaning {
        state,
        model: meaning.model,
        passages: count(meaning.passages),
        understood: count(meaning.understood),
        failed: count(failed),
    }
}

pub(super) fn finish(finish: FinishReason) -> TextFinishReason {
    match finish {
        FinishReason::Stop => TextFinishReason::Stop,
        FinishReason::Length => TextFinishReason::Length,
        FinishReason::Cancelled => TextFinishReason::Cancelled,
        FinishReason::ToolCalls => TextFinishReason::ToolCalls,
    }
}

/// Dart counts the letters of a text in UTF-16 units, Rust in bytes.
fn mark(text: &str, line: &Range<usize>) -> KnowledgeMark {
    let units = |text: &str| count(text.encode_utf16().count() as u64);
    let start = units(&text[..line.start]);
    KnowledgeMark {
        start,
        end: start + units(&text[line.clone()]),
    }
}

pub(super) fn evidence(evidence: Evidence) -> KnowledgeEvidence {
    let marks = evidence.lines.iter();
    KnowledgeEvidence {
        place: evidence.place,
        marks: marks.map(|line| mark(&evidence.excerpt, line)).collect(),
        excerpt: evidence.excerpt,
    }
}

pub(super) fn unsure(unsure: Unsure) -> KnowledgeUnsure {
    KnowledgeUnsure {
        reason: match unsure.why {
            Why::SaysSo => KnowledgeUnsureReason::SaysSo,
            Why::NotInSources => KnowledgeUnsureReason::NotInSources,
            Why::FromOrders => KnowledgeUnsureReason::FromOrders,
            Why::OtherFits => KnowledgeUnsureReason::OtherFits,
        },
        missing: unsure.missing,
        places: unsure.places,
        text: unsure.text,
    }
}

pub(super) fn event(kind: KnowledgeEventKind) -> KnowledgeEvent {
    KnowledgeEvent {
        kind,
        found: None,
        text: None,
        cited: Vec::new(),
        shown: 0,
        finish_reason: None,
        prompt_tokens: None,
        completion_tokens: None,
        failure: None,
        evidence: Vec::new(),
        unsure: None,
    }
}

pub(super) fn failed(failure: KnowledgeFailure) -> KnowledgeEvent {
    KnowledgeEvent {
        failure: Some(failure),
        ..event(KnowledgeEventKind::Failed)
    }
}
