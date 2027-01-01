//! [`ModelSession`] on the CPU with models of a few operators: the inputs by name, the outputs, and which step refused.
#![cfg(any(target_os = "linux", windows))]

#[path = "common/onnx.rs"]
mod onnx;

use std::path::{Path, PathBuf};

use kataglyphis_ort::device::Device;
use kataglyphis_ort::provider::ProviderUnavailable;
use kataglyphis_ort::session::{Input, LoadError, ModelSession, RunError, Settings};
use onnx::{bytes, file, int, node, value, DYNAMIC, FLOAT, INT64};

const SETTINGS: Settings = Settings {
    intra_threads: 1,
    inter_threads: None,
    spin: false,
    parallel: false,
    memory_pattern: true,
    profile: None,
};

/// A folder of this test's own, so that tests that run at once share no file.
fn folder(test: &str) -> PathBuf {
    let folder =
        std::env::temp_dir().join(format!("oxidant-session-{}-{test}", std::process::id()));
    std::fs::create_dir_all(&folder).unwrap();
    folder
}

/// `left` and `right` of any number of pairs, their difference and their product, and a word of metadata.
fn pairs(folder: &Path) -> PathBuf {
    let pair = |name| value(name, FLOAT, &[DYNAMIC, 2]);
    let graph = [
        bytes(1, &node("Sub", &["left", "right"], &["difference"], &[])),
        bytes(1, &node("Mul", &["left", "right"], &["product"], &[])),
        bytes(2, b"pairs"),
        bytes(11, &pair("left")),
        bytes(11, &pair("right")),
        bytes(12, &pair("difference")),
        bytes(12, &pair("product")),
    ]
    .concat();
    let word = [bytes(1, b"task"), bytes(2, b"pairs")].concat();
    let path = folder.join("pairs.onnx");
    std::fs::write(&path, file(&graph, &bytes(14, &word))).unwrap();
    path
}

/// An output of whole numbers, which a host that reads floats must never see as floats.
fn whole_numbers(folder: &Path) -> PathBuf {
    let cast = node("Cast", &["images"], &["ids"], &[int("to", INT64)]);
    let graph = [
        bytes(1, &cast),
        bytes(2, b"ids"),
        bytes(11, &value("images", FLOAT, &[1, 2])),
        bytes(12, &value("ids", INT64, &[1, 2])),
    ]
    .concat();
    let path = folder.join("ids.onnx");
    std::fs::write(&path, file(&graph, &[])).unwrap();
    path
}

fn input<'a>(name: &'a str, values: &'a [f32], shape: &'a [usize]) -> Input<'a> {
    Input {
        name,
        values,
        shape,
    }
}

#[test]
fn inputs_go_by_name_and_every_output_comes_back_in_the_model_s_order() {
    let folder = folder("names");
    let session = ModelSession::load(&pairs(&folder), Device::Cpu, &SETTINGS).unwrap();
    assert_eq!(session.device(), "cpu");
    assert!(format!("{session:?}").contains("device: Cpu, profiling: false"));
    assert_eq!(session.intra_threads(), 1);
    assert_eq!(session.input_names(), ["left", "right"]);
    assert_eq!(session.output_names(), ["difference", "product"]);
    let declared = Some(Some(vec![None, Some(2)]));
    assert_eq!(session.input_shape("right"), declared);
    assert_eq!(session.output_shape("product"), declared);
    assert_eq!(session.input_shape("product"), None);
    assert_eq!(session.custom_metadata("task").unwrap().unwrap(), "pairs");
    assert_eq!(session.custom_metadata("names").unwrap(), None);

    let outputs = session
        .run(&[
            input("right", &[1.0, 2.0, 3.0, 4.0], &[2, 2]),
            input("left", &[5.0, 5.0, 5.0, 5.0], &[2, 2]),
        ])
        .unwrap();
    assert_eq!((outputs.len(), outputs.is_empty()), (2, false));
    let (shape, values) = outputs.get(0).unwrap();
    assert_eq!((shape, values), (&[2, 2][..], &[4.0, 3.0, 2.0, 1.0][..]));
    assert_eq!(outputs.get(1).unwrap().1, [5.0, 10.0, 15.0, 20.0]);
    assert!(outputs.get(2).is_none());
    std::fs::remove_dir_all(folder).unwrap();
}

/// Two inputs of whole numbers, as a language model takes them, and floats as the answer.
fn token_ids(folder: &Path) -> PathBuf {
    let row = |name| value(name, INT64, &[DYNAMIC, DYNAMIC]);
    let graph = [
        bytes(1, &node("Mul", &["ids", "mask"], &["kept"], &[])),
        bytes(1, &node("Cast", &["kept"], &["point"], &[int("to", FLOAT)])),
        bytes(2, b"tokens"),
        bytes(11, &row("ids")),
        bytes(11, &row("mask")),
        bytes(12, &value("point", FLOAT, &[DYNAMIC, DYNAMIC])),
    ]
    .concat();
    let path = folder.join("tokens.onnx");
    std::fs::write(&path, file(&graph, &[])).unwrap();
    path
}

#[test]
fn whole_numbers_go_in_where_the_model_takes_them() {
    let folder = folder("tokens");
    let session = ModelSession::load(&token_ids(&folder), Device::Cpu, &SETTINGS).unwrap();
    let row = |name, values: &'static [i64]| Input {
        name,
        values,
        shape: &[1, 3],
    };
    let point = session.run(&[row("ids", &[2, 262_143, 1]), row("mask", &[1, 1, 0])]);
    assert_eq!(point.unwrap().get(0).unwrap().1, [2.0, 262_143.0, 0.0]);
    let floats = [1.0; 3];
    let wrong = session.run(&[
        input("ids", &floats, &[1, 3]),
        input("mask", &floats, &[1, 3]),
    ]);
    assert!(matches!(wrong.unwrap_err(), RunError::Run(_)));
    std::fs::remove_dir_all(folder).unwrap();
}

#[test]
fn a_run_refuses_what_the_model_cannot_take_or_a_host_cannot_read() {
    let folder = folder("refusals");
    let session = ModelSession::load(&pairs(&folder), Device::Cpu, &SETTINGS).unwrap();
    let two = [1.0, 2.0];
    let wrong = session.run(&[input("left", &two, &[2, 2]), input("right", &two, &[1, 2])]);
    assert_eq!(wrong.unwrap_err(), RunError::InputShape);
    let endless = session.run(&[input("left", &two, &[usize::MAX, 2])]);
    assert_eq!(endless.unwrap_err(), RunError::InputShape);
    let unknown = session.run(&[input("left", &two, &[1, 2]), input("write", &two, &[1, 2])]);
    assert!(matches!(unknown.unwrap_err(), RunError::Run(why) if why.contains("write")));
    let nul = session.run(&[input("le\0ft", &two, &[1, 2])]);
    assert!(matches!(nul.unwrap_err(), RunError::Run(_)));
    // The refusals leave a session that still runs.
    let good = session.run(&[input("left", &two, &[1, 2]), input("right", &two, &[1, 2])]);
    assert_eq!(good.unwrap().get(1).unwrap().1, [1.0, 4.0]);

    let ids = ModelSession::load(&whole_numbers(&folder), Device::Cpu, &SETTINGS).unwrap();
    let refused = ids.run(&[input("images", &two, &[1, 2])]);
    assert_eq!(refused.unwrap_err(), RunError::OutputType);
    std::fs::remove_dir_all(folder).unwrap();
}

/// Eight threads run one session 200 times each, and every run must answer its own input.
fn threads_get_their_own_answers(session: &ModelSession) {
    std::thread::scope(|scope| {
        for thread in 0..8_u16 {
            scope.spawn(move || {
                let left = [f32::from(thread), 7.0];
                for _ in 0..200 {
                    let outputs = session
                        .run(&[
                            input("left", &left, &[1, 2]),
                            input("right", &[2.0, 1.0], &[1, 2]),
                        ])
                        .unwrap();
                    assert_eq!(outputs.get(1).unwrap().1, [left[0] * 2.0, 7.0]);
                }
            });
        }
    });
}

#[test]
fn threads_share_a_session_and_each_gets_its_own_answer() {
    let folder = folder("threads");
    let session = ModelSession::load(&pairs(&folder), Device::Cpu, &SETTINGS).unwrap();
    threads_get_their_own_answers(&session);
    std::fs::remove_dir_all(folder).unwrap();
}

#[test]
#[ignore = "needs a graphics card: AMD's on Linux, any for DirectX 12 on Windows"]
fn a_graphics_card_computes_the_model_for_every_thread() {
    let folder = folder("card");
    let prefix = folder.join("profile");
    let settings = Settings {
        profile: Some(&prefix),
        ..SETTINGS
    };
    let (device, provider) = if cfg!(windows) {
        (Device::Directml(Some(0)), "DmlExecutionProvider")
    } else {
        (Device::Migraphx(Some(0)), "MIGraphX")
    };
    let mut session = ModelSession::load(&pairs(&folder), device, &settings).unwrap();
    threads_get_their_own_answers(&session);
    let profile = std::fs::read_to_string(session.end_profiling().unwrap().unwrap()).unwrap();
    // The CPU gives the same answers, so only the profile says who computed them.
    let ran = profile.replace(' ', "");
    assert!(
        ran.contains(&format!(r#""provider":"{provider}""#)),
        "{provider} ran nothing"
    );
    std::fs::remove_dir_all(folder).unwrap();
}

#[test]
fn a_profile_is_written_once_and_named() {
    let folder = folder("profile");
    let prefix = folder.join("profile");
    let settings = Settings {
        profile: Some(&prefix),
        inter_threads: Some(2),
        parallel: true,
        ..SETTINGS
    };
    let mut session = ModelSession::load(&pairs(&folder), Device::Cpu, &settings).unwrap();
    let file = PathBuf::from(session.end_profiling().unwrap().unwrap());
    assert!(file.starts_with(&folder) && file.is_file(), "{file:?}");
    assert!(
        session.end_profiling().is_none(),
        "the profile ended before"
    );
    let mut plain = ModelSession::load(&pairs(&folder), Device::Cpu, &SETTINGS).unwrap();
    assert!(plain.end_profiling().is_none());
    std::fs::remove_dir_all(folder).unwrap();
}

#[test]
fn a_load_says_which_step_refused() {
    let folder = folder("steps");
    let missing = ModelSession::load(&folder.join("none.onnx"), Device::Cpu, &SETTINGS);
    assert!(matches!(missing.unwrap_err(), LoadError::Model(_)));
    let model = pairs(&folder);
    let timed = ModelSession::load(&model, Device::Auto, &SETTINGS);
    assert!(matches!(timed.unwrap_err(), LoadError::Settings(_)));

    // The device of the other system: it fails by name and never becomes a session on the CPU.
    let (elsewhere, provider) = match cfg!(windows) {
        true => (Device::Migraphx(None), "MIGraphX"),
        false => (Device::Directml(None), "DmlExecutionProvider"),
    };
    let refused = ModelSession::load(&model, elsewhere, &SETTINGS).unwrap_err();
    let LoadError::Provider(why) = refused else {
        panic!("{refused:?}")
    };
    let unavailable = why.downcast_ref::<ProviderUnavailable>().unwrap();
    assert_eq!(unavailable.provider, provider);
    std::fs::remove_dir_all(folder).unwrap();
}

#[test]
fn onednn_computes_with_the_threads_it_is_given() {
    let folder = folder("onednn");
    let session = ModelSession::load(&pairs(&folder), Device::Dnnl, &SETTINGS);
    if cfg!(all(target_os = "linux", target_arch = "x86_64")) {
        let session = session.unwrap();
        let (left, right) = ([3.0, 4.0], [1.0, 2.0]);
        let outputs = session.run(&[
            input("left", &left, &[1, 2]),
            input("right", &right, &[1, 2]),
        ]);
        assert_eq!(outputs.unwrap().get(1).unwrap().1, [3.0, 8.0]);
        assert_eq!(session.device(), "dnnl");
    } else if let Err(refused) = session {
        // Windows has oneDNN where its library lies beside ONNX Runtime, every other target never.
        assert!(matches!(refused, LoadError::Provider(_)), "{refused:?}");
    }
    std::fs::remove_dir_all(folder).unwrap();
}
