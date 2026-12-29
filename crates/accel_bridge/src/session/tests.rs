use super::ffi::{Declared, Input, Provider, Settings, Status};
use super::*;

#[path = "../../../ort/tests/common/onnx.rs"]
mod onnx;

use onnx::{bytes, file, int, node, value, DYNAMIC, FLOAT, INT64};

fn folder(test: &str) -> PathBuf {
    let folder = std::env::temp_dir().join(format!("oxidant-bridge-{}-{test}", std::process::id()));
    std::fs::create_dir_all(&folder).unwrap();
    folder
}

/// `twice` is `images` added to itself and `ids` its whole numbers, which is left out unless `whole`.
fn model(folder: &Path, whole: bool) -> String {
    let mut graph = [
        bytes(1, &node("Add", &["images", "images"], &["twice"], &[])),
        bytes(2, b"twice"),
        bytes(11, &value("images", FLOAT, &[DYNAMIC, 2])),
        bytes(12, &value("twice", FLOAT, &[DYNAMIC, 2])),
    ]
    .concat();
    if whole {
        let cast = node("Cast", &["images"], &["ids"], &[int("to", INT64)]);
        graph.extend([bytes(1, &cast), bytes(12, &value("ids", INT64, &[1, 2]))].concat());
    }
    let word = [bytes(1, b"task"), bytes(2, b"twice")].concat();
    let path = folder.join(if whole { "whole.onnx" } else { "twice.onnx" });
    std::fs::write(&path, file(&graph, &bytes(14, &word))).unwrap();
    path.to_str().unwrap().to_owned()
}

fn on_the_cpu(model: &str) -> Settings<'_> {
    Settings {
        model: model.as_bytes(),
        provider: Provider::Cpu,
        device_id: 0,
        intra_threads: 2,
        inter_threads: 1,
        parallel: false,
        memory_pattern: true,
        profile_prefix: b"",
    }
}

fn input<'a>(name: &'a [u8], values: &'a [f32]) -> Input<'a> {
    Input {
        name,
        values,
        shape: &[1, 2],
    }
}

#[test]
fn a_model_opens_runs_and_describes_itself() {
    let folder = folder("runs");
    let model = model(&folder, false);
    let mut session = new_session();
    assert!(!session.is_open());
    assert_eq!(session.intra_threads(), 0);
    let opened = session.open(&on_the_cpu(&model));
    assert_eq!((opened.status, opened.reason.as_str()), (Status::Ok, ""));
    assert!(session.is_open());
    assert_eq!(session.intra_threads(), 2);
    assert_eq!(session.input_names(), ["images"]);
    assert_eq!(session.output_names(), ["twice"]);
    let sides = Declared {
        known: true,
        tensor: true,
        sides: vec![-1, 2],
    };
    assert_eq!(session.input_shape(b"images"), sides);
    assert_eq!(session.output_shape(b"twice"), sides);
    assert_eq!(session.output_shape(b"images"), Declared::default());
    assert_eq!(session.custom_metadata(b"task").text, "twice");
    let absent = session.custom_metadata(b"names");
    assert_eq!(
        (absent.failure.status, absent.text.as_str()),
        (Status::Ok, "")
    );

    let outputs = session.run(&[input(b"images", &[1.5, -2.0])]);
    assert_eq!(outputs.failure().status, Status::Ok);
    assert_eq!(outputs.count(), 1);
    assert_eq!(outputs.shape(0), [1, 2]);
    assert_eq!(outputs.values(0), [3.0, -4.0]);
    assert!(outputs.milliseconds() > 0.0);
    assert!(outputs.values(1).is_empty() && outputs.shape(1).is_empty());
    std::fs::remove_dir_all(folder).unwrap();
}

#[test]
fn a_refused_run_says_why_and_gives_no_output() {
    let folder = folder("refused");
    let (twice, whole) = (model(&folder, false), model(&folder, true));
    let mut session = new_session();
    let two = [1.0, 2.0];
    let status = |session: &Session, inputs: &[Input]| {
        let outputs = session.run(inputs);
        assert_eq!(outputs.count(), 0);
        assert_eq!(outputs.milliseconds(), 0.0);
        let failure = outputs.failure();
        assert!(!failure.reason.is_empty(), "{failure:?}");
        failure.status
    };
    assert_eq!(status(&session, &[input(b"images", &two)]), Status::NotOpen);
    assert_eq!(session.open(&on_the_cpu(&twice)).status, Status::Ok);
    let short = [input(b"images", &two[..1])];
    assert_eq!(status(&session, &short), Status::InputShape);
    assert_eq!(status(&session, &[input(b"image", &two)]), Status::Run);
    assert_eq!(status(&session, &[input(b"\xff", &two)]), Status::Run);
    assert_eq!(session.open(&on_the_cpu(&whole)).status, Status::Ok);
    assert_eq!(
        status(&session, &[input(b"images", &two)]),
        Status::OutputType
    );
    std::fs::remove_dir_all(folder).unwrap();
}

#[test]
fn a_failed_load_closes_the_session_and_names_its_step() {
    let folder = folder("steps");
    let model = model(&folder, false);
    let mut session = new_session();
    let good = on_the_cpu(&model);
    let elsewhere = match cfg!(windows) {
        true => Provider::MigraphX,
        false => Provider::DirectMl,
    };
    let missing = folder.join("none.onnx").to_str().unwrap().to_owned();
    for (settings, status) in [
        (
            Settings {
                provider: elsewhere,
                ..good
            },
            Status::ProviderUnavailable,
        ),
        (
            Settings {
                provider: Provider { repr: 99 },
                ..good
            },
            Status::ProviderUnavailable,
        ),
        (
            Settings {
                provider: Provider::Qnn,
                device_id: -1,
                ..good
            },
            Status::Settings,
        ),
        (
            Settings {
                intra_threads: -1,
                ..good
            },
            Status::Settings,
        ),
        (
            Settings {
                inter_threads: -1,
                ..good
            },
            Status::Settings,
        ),
        (on_the_cpu(&missing), Status::Model),
    ] {
        assert_eq!(session.open(&good).status, Status::Ok);
        let failure = session.open(&settings);
        assert_eq!(failure.status, status, "{failure:?}");
        assert!(!failure.reason.is_empty());
        assert!(!session.is_open(), "{failure:?}");
        assert_eq!(session.intra_threads(), 0);
    }
    std::fs::remove_dir_all(folder).unwrap();
}

#[test]
fn a_second_npu_is_refused_by_its_number() {
    let folder = folder("npu");
    let model = model(&folder, false);
    let mut session = new_session();
    for provider in [Provider::Qnn, Provider::Spacemit] {
        let failure = session.open(&Settings {
            provider,
            device_id: 3,
            ..on_the_cpu(&model)
        });
        assert_eq!(failure.status, Status::ProviderUnavailable, "{failure:?}");
        // A machine without an NPU fails with the same status, so only the reason shows which rule refused it.
        assert!(failure.reason.contains("number 3"), "{failure:?}");
    }
}

#[test]
fn a_profile_ends_once() {
    let folder = folder("profile");
    let model = model(&folder, false);
    let mut session = new_session();
    assert_eq!(session.end_profiling().failure.status, Status::NotOpen);
    let prefix = folder.join("profile").to_str().unwrap().to_owned();
    let profiled = Settings {
        profile_prefix: prefix.as_bytes(),
        ..on_the_cpu(&model)
    };
    assert_eq!(session.open(&profiled).status, Status::Ok);
    let ended = session.end_profiling();
    assert_eq!(ended.failure.status, Status::Ok);
    assert!(Path::new(&ended.text).is_file(), "{ended:?}");
    assert_eq!(session.end_profiling().failure.status, Status::NotProfiling);
    std::fs::remove_dir_all(folder).unwrap();
}

#[test]
fn a_provider_is_available_where_it_can_run_and_only_a_plugin_is_registered() {
    assert!(provider_available(Provider::Cpu));
    let elsewhere = match cfg!(windows) {
        true => Provider::MigraphX,
        false => Provider::DirectMl,
    };
    assert!(!provider_available(elsewhere));
    assert!(!provider_available(Provider { repr: 99 }));
    for built_in in [Provider::Cpu, Provider::Xnnpack] {
        assert_eq!(register_plugin(built_in).status, Status::Ok);
    }
    let refused = register_plugin(elsewhere);
    assert_eq!(refused.status, Status::ProviderUnavailable);
    assert!(
        refused.reason.contains("ProviderUnavailable"),
        "{refused:?}"
    );
}

#[test]
fn the_shipped_thread_count_is_the_family_s() {
    assert!((1..=8).contains(&shipped_threads()));
}

#[test]
fn a_provider_keeps_the_number_of_its_card() {
    for (provider, id, wanted) in [
        (Provider::Cpu, 0, Device::Cpu),
        (Provider::Cuda, 1, Device::Cuda(Some(1))),
        (Provider::MigraphX, 2, Device::Migraphx(Some(2))),
        (Provider::DirectMl, 1, Device::Directml(Some(1))),
        (Provider::Xnnpack, 0, Device::Xnnpack),
        (Provider::Dnnl, 0, Device::Dnnl),
        (Provider::Qnn, 0, Device::Qnn),
        (Provider::Spacemit, 0, Device::Spacemit),
    ] {
        assert_eq!(device(provider, id), Ok(wanted));
    }
}

#[test]
fn a_provider_is_available_exactly_where_a_model_opens_on_it() {
    let folder = folder("available");
    let model = model(&folder, false);
    let mut session = new_session();
    for provider in [Provider::Xnnpack, Provider::Dnnl, Provider::Cuda] {
        let opened = session.open(&Settings {
            provider,
            ..on_the_cpu(&model)
        });
        assert_eq!(
            opened.status == Status::Ok,
            provider_available(provider),
            "{provider:?}: {opened:?}"
        );
    }
    std::fs::remove_dir_all(folder).unwrap();
}

#[test]
fn a_plugin_without_its_module_is_not_registered_and_says_so() {
    let registered = register_plugin(Provider::Cuda);
    if provider_available(Provider::Cuda) {
        assert_eq!(registered.status, Status::Ok, "{registered:?}");
    } else {
        assert_eq!(registered.status, Status::ProviderUnavailable);
        assert!(!registered.reason.is_empty());
    }
}

#[test]
fn a_host_names_its_onnx_runtime_once() {
    // The one the search finds, so the tests beside this one load what they would have loaded.
    let library = ort_dylib::chain_ort_path().unwrap();
    let library = library.as_os_str().as_encoded_bytes();
    assert!(host_links(library));
    assert!(!host_links(b"/elsewhere/libonnxruntime.so"));
    assert!(host_links(library));
}

#[test]
fn every_step_of_a_load_and_a_run_has_a_status_of_its_own() {
    let why = || anyhow::anyhow!("the reason");
    let unavailable = anyhow::Error::new(ProviderUnavailable {
        provider: "MIGraphX",
        reason: "has no card".to_owned(),
    });
    for (failed, status) in [
        (LoadError::Settings(why()), Status::Settings),
        (LoadError::Profile(why()), Status::Profiling),
        (LoadError::Provider(why()), Status::Settings),
        (
            LoadError::Provider(unavailable),
            Status::ProviderUnavailable,
        ),
        (LoadError::Model(why()), Status::Model),
    ] {
        assert_eq!(not_loaded(&failed), (status, failed.to_string()));
    }
    let why = || "the reason".to_owned();
    assert_eq!(not_run(RunError::Input(why())), (Status::Input, why()));
    assert_eq!(not_run(RunError::Run(why())), (Status::Run, why()));
}

#[test]
fn a_panic_becomes_a_failure_with_its_reason() {
    let why = || "index out of bounds".to_owned();
    let outputs = lost(why());
    assert_eq!(outputs.count(), 0);
    for failure in [panicked(why()), outputs.failure(), unread(why()).failure] {
        assert_eq!((failure.status, failure.reason), (Status::Failed, why()));
    }
}
