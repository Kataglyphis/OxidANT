//! The chain's ONNX Runtime GenAI through its C API, loaded at run time from the chain install and verified like ORT.

use std::cell::RefCell;
use std::ffi::{c_char, c_void, CStr, CString};
use std::path::{Path, PathBuf};
use std::sync::OnceLock;
use std::time::Instant;

use crate::loaded_module;
use crate::reply::ReplyStream;
use crate::tools::{forced_call_schema, forces_call, template_tools};
use crate::{
    check_request, decode_rate, messages_json, unit_length, CancelToken, ChatMessage, FinishReason,
    GenerationOptions, GenerationResult, TextBackend, TextError,
};

#[cfg(windows)]
const LIBRARY: &str = "onnxruntime-genai.dll";
#[cfg(not(windows))]
const LIBRARY: &str = "libonnxruntime-genai.so";

/// The chain install the family images carry when no variable names it.
#[cfg(not(windows))]
const IMAGE_CHAIN_DIR: &str = "/usr/local/lib/onnxruntime-genai/lib";

/// The chain's GenAI build tree, which its bundled dependencies embed through `__FILE__`; must match the hub's build.
#[cfg(windows)]
const CHAIN_BUILD_MARKER: &str = r"C:\temp\onnx-genai-src\build\";
#[cfg(not(windows))]
const CHAIN_BUILD_MARKER: &str = "/opt/onnxruntime-genai/build/";

/// A GenAI built without llguidance accepts the guidance and refuses the generator with this message.
const NO_GUIDANCE: &str = "Guidance is unavailable in this build";

/// The output GenAI's model builder adds with `include_hidden_states=true`; it has no embedding call of its own.
const HIDDEN_STATES: &CStr = c"hidden_states";

/// `OgaElementType_float32`.
const ELEMENT_FLOAT32: i32 = 1;

#[repr(C)]
struct Opaque {
    _private: [u8; 0],
}

type Status = *mut Opaque;
type Handle = *mut Opaque;

struct Api {
    result_get_error: unsafe extern "C" fn(Status) -> *const c_char,
    destroy_result: unsafe extern "C" fn(Status),
    create_config: unsafe extern "C" fn(*const c_char, *mut Handle) -> Status,
    config_clear_providers: unsafe extern "C" fn(Handle) -> Status,
    config_append_provider: unsafe extern "C" fn(Handle, *const c_char) -> Status,
    config_set_provider_option:
        unsafe extern "C" fn(Handle, *const c_char, *const c_char, *const c_char) -> Status,
    destroy_config: unsafe extern "C" fn(Handle),
    create_model_from_config: unsafe extern "C" fn(Handle, *mut Handle) -> Status,
    destroy_model: unsafe extern "C" fn(Handle),
    create_tokenizer: unsafe extern "C" fn(Handle, *mut Handle) -> Status,
    destroy_tokenizer: unsafe extern "C" fn(Handle),
    tokenizer_get_eos_token_ids:
        unsafe extern "C" fn(Handle, *mut *const i32, *mut usize) -> Status,
    tokenizer_apply_chat_template: unsafe extern "C" fn(
        Handle,
        *const c_char,
        *const c_char,
        *const c_char,
        bool,
        *mut *const c_char,
    ) -> Status,
    destroy_string: unsafe extern "C" fn(*const c_char),
    create_sequences: unsafe extern "C" fn(*mut Handle) -> Status,
    destroy_sequences: unsafe extern "C" fn(Handle),
    tokenizer_encode: unsafe extern "C" fn(Handle, *const c_char, Handle) -> Status,
    sequences_get_sequence_count: unsafe extern "C" fn(Handle, usize) -> usize,
    create_tokenizer_stream: unsafe extern "C" fn(Handle, *mut Handle) -> Status,
    destroy_tokenizer_stream: unsafe extern "C" fn(Handle),
    tokenizer_stream_decode: unsafe extern "C" fn(Handle, i32, *mut *const c_char) -> Status,
    create_generator_params: unsafe extern "C" fn(Handle, *mut Handle) -> Status,
    destroy_generator_params: unsafe extern "C" fn(Handle),
    set_search_number: unsafe extern "C" fn(Handle, *const c_char, f64) -> Status,
    set_search_bool: unsafe extern "C" fn(Handle, *const c_char, bool) -> Status,
    set_guidance:
        Option<unsafe extern "C" fn(Handle, *const c_char, *const c_char, bool) -> Status>,
    create_generator: unsafe extern "C" fn(Handle, Handle, *mut Handle) -> Status,
    destroy_generator: unsafe extern "C" fn(Handle),
    append_token_sequences: unsafe extern "C" fn(Handle, Handle) -> Status,
    is_done: unsafe extern "C" fn(Handle) -> bool,
    generate_next_token: unsafe extern "C" fn(Handle) -> Status,
    get_next_tokens: unsafe extern "C" fn(Handle, *mut *const i32, *mut usize) -> Status,
    get_output: unsafe extern "C" fn(Handle, *const c_char, *mut Handle) -> Status,
    destroy_tensor: unsafe extern "C" fn(Handle),
    tensor_get_type: unsafe extern "C" fn(Handle, *mut i32) -> Status,
    tensor_get_shape_rank: unsafe extern "C" fn(Handle, *mut usize) -> Status,
    tensor_get_shape: unsafe extern "C" fn(Handle, *mut i64, usize) -> Status,
    tensor_get_data: unsafe extern "C" fn(Handle, *mut *mut c_void) -> Status,
    /// `None` on a GenAI without it: then a thread count cannot be set at load.
    config_overlay: Option<unsafe extern "C" fn(Handle, *const c_char) -> Status>,
    /// `None` on a GenAI without these symbols: then every turn takes a fresh generator.
    continuation: Option<Continuation>,
    _library: libloading::Library,
}

/// What a greedy turn needs to continue the last generator instead of starting over.
#[derive(Clone, Copy)]
struct Continuation {
    sequence_data: unsafe extern "C" fn(Handle, usize) -> *const i32,
    append_tokens: unsafe extern "C" fn(Handle, *const i32, usize) -> Status,
    rewind_to: unsafe extern "C" fn(Handle, usize) -> Status,
    held_count: unsafe extern "C" fn(Handle, usize) -> usize,
    held_data: unsafe extern "C" fn(Handle, usize) -> *const i32,
}

/// Room a greedy generator keeps for the turns after this one; its KV buffer is as long (45 KB a token for SmolLM2-135M).
const TURN_HEADROOM: usize = 1024;

macro_rules! lookup {
    ($library:expr, $name:literal) => {
        // SAFETY: each field's type is the C signature ort_genai_c.h declares for this symbol.
        unsafe { $library.get(concat!($name, "\0").as_bytes()) }
    };
}

macro_rules! bind {
    ($library:expr, $name:literal) => {{
        let symbol = lookup!($library, $name)
            .map_err(|e| format!("{} is missing from the loaded library: {e}", $name))?;
        *symbol
    }};
}

impl Api {
    fn bind(library: libloading::Library) -> Result<Self, String> {
        Ok(Self {
            result_get_error: bind!(library, "OgaResultGetError"),
            destroy_result: bind!(library, "OgaDestroyResult"),
            create_config: bind!(library, "OgaCreateConfig"),
            config_clear_providers: bind!(library, "OgaConfigClearProviders"),
            config_append_provider: bind!(library, "OgaConfigAppendProvider"),
            config_set_provider_option: bind!(library, "OgaConfigSetProviderOption"),
            destroy_config: bind!(library, "OgaDestroyConfig"),
            create_model_from_config: bind!(library, "OgaCreateModelFromConfig"),
            destroy_model: bind!(library, "OgaDestroyModel"),
            create_tokenizer: bind!(library, "OgaCreateTokenizer"),
            destroy_tokenizer: bind!(library, "OgaDestroyTokenizer"),
            tokenizer_get_eos_token_ids: bind!(library, "OgaTokenizerGetEosTokenIds"),
            tokenizer_apply_chat_template: bind!(library, "OgaTokenizerApplyChatTemplate"),
            destroy_string: bind!(library, "OgaDestroyString"),
            create_sequences: bind!(library, "OgaCreateSequences"),
            destroy_sequences: bind!(library, "OgaDestroySequences"),
            tokenizer_encode: bind!(library, "OgaTokenizerEncode"),
            sequences_get_sequence_count: bind!(library, "OgaSequencesGetSequenceCount"),
            create_tokenizer_stream: bind!(library, "OgaCreateTokenizerStream"),
            destroy_tokenizer_stream: bind!(library, "OgaDestroyTokenizerStream"),
            tokenizer_stream_decode: bind!(library, "OgaTokenizerStreamDecode"),
            create_generator_params: bind!(library, "OgaCreateGeneratorParams"),
            destroy_generator_params: bind!(library, "OgaDestroyGeneratorParams"),
            set_search_number: bind!(library, "OgaGeneratorParamsSetSearchNumber"),
            set_search_bool: bind!(library, "OgaGeneratorParamsSetSearchBool"),
            // An older GenAI lacks this symbol.
            set_guidance: lookup!(library, "OgaGeneratorParamsSetGuidance")
                .ok()
                .map(|symbol| *symbol),
            create_generator: bind!(library, "OgaCreateGenerator"),
            destroy_generator: bind!(library, "OgaDestroyGenerator"),
            append_token_sequences: bind!(library, "OgaGenerator_AppendTokenSequences"),
            is_done: bind!(library, "OgaGenerator_IsDone"),
            generate_next_token: bind!(library, "OgaGenerator_GenerateNextToken"),
            get_next_tokens: bind!(library, "OgaGenerator_GetNextTokens"),
            get_output: bind!(library, "OgaGenerator_GetOutput"),
            destroy_tensor: bind!(library, "OgaDestroyTensor"),
            tensor_get_type: bind!(library, "OgaTensorGetType"),
            tensor_get_shape_rank: bind!(library, "OgaTensorGetShapeRank"),
            tensor_get_shape: bind!(library, "OgaTensorGetShape"),
            tensor_get_data: bind!(library, "OgaTensorGetData"),
            config_overlay: lookup!(library, "OgaConfigOverlay")
                .ok()
                .map(|symbol| *symbol),
            continuation: (|| {
                Some(Continuation {
                    sequence_data: *lookup!(library, "OgaSequencesGetSequenceData").ok()?,
                    append_tokens: *lookup!(library, "OgaGenerator_AppendTokens").ok()?,
                    rewind_to: *lookup!(library, "OgaGenerator_RewindTo").ok()?,
                    held_count: *lookup!(library, "OgaGenerator_GetSequenceCount").ok()?,
                    held_data: *lookup!(library, "OgaGenerator_GetSequenceData").ok()?,
                })
            })(),
            _library: library,
        })
    }

    /// `Ok` for a null status, else the library's message, the status released.
    fn check(&self, status: Status, what: &str) -> Result<(), String> {
        if status.is_null() {
            return Ok(());
        }
        // SAFETY: a non-null status owns a NUL-terminated message until it is released here, exactly once.
        let message = unsafe {
            let message = CStr::from_ptr((self.result_get_error)(status))
                .to_string_lossy()
                .into_owned();
            (self.destroy_result)(status);
            message
        };
        let failure = format!("{what}: {message}");
        log::error!("ONNX Runtime GenAI: {failure}");
        GENAI_FAILURE.with_borrow_mut(|last| *last = Some(failure.clone()));
        Err(failure)
    }
}

thread_local! {
    static GENAI_FAILURE: RefCell<Option<String>> = const { RefCell::new(None) };
}

/// GenAI's own words, `<step>: <message>`, for this thread's last failed GenAI call since the last take; `None` when
/// GenAI refused nothing, so a failure without them is OxidANT's own refusal.
pub fn take_genai_failure() -> Option<String> {
    GENAI_FAILURE.with_borrow_mut(Option::take)
}

/// Where the library is looked for: beside the executable, beside the library that holds this code, the chain install,
/// then the chain's Python wheel; no bare name, which finds any copy.
pub fn library_candidates(
    exe_dir: Option<&Path>,
    module_dir: Option<&Path>,
    genai_root: Option<&Path>,
) -> Vec<PathBuf> {
    let mut candidates: Vec<PathBuf> = exe_dir.map(|d| d.join(LIBRARY)).into_iter().collect();
    // A host such as Python runs this code from a library that ships GenAI beside it (owner D17).
    if let Some(beside) = module_dir.map(|d| d.join(LIBRARY)) {
        if !candidates.contains(&beside) {
            candidates.push(beside);
        }
    }
    if let Some(root) = genai_root {
        candidates.extend(
            ["bin", "lib"]
                .iter()
                .map(|sub| root.join(sub).join(LIBRARY)),
        );
    }
    #[cfg(not(windows))]
    candidates.push(Path::new(IMAGE_CHAIN_DIR).join(LIBRARY));
    // Python has the chain's wheel as a package beside this code's; last, since a pip copy there would end the search.
    if let Some(site) = module_dir.and_then(Path::parent) {
        candidates.push(site.join("onnxruntime_genai").join(LIBRARY));
    }
    candidates
}

pub use kataglyphis_core::provenance::embeds_marker;

/// Refuses a GenAI that was not built in the chain's tree: a pip, NuGet or downloaded copy.
pub fn verify_chain_build(path: &Path) -> Result<(), String> {
    let bytes = std::fs::read(path).map_err(|e| format!("cannot read {}: {e}", path.display()))?;
    if embeds_marker(&bytes, CHAIN_BUILD_MARKER) {
        return Ok(());
    }
    Err(format!(
        "{} is not the family's chain-built GenAI: it does not embed the chain build path '{CHAIN_BUILD_MARKER}'",
        path.display()
    ))
}

/// The directory of the executable or library this code runs from, which differs from the executable's in a host.
pub fn module_dir() -> Option<PathBuf> {
    let address = module_dir as fn() -> Option<PathBuf> as *const c_void;
    let path = loaded_module::path_for_address(address).ok()?;
    path.parent().map(Path::to_path_buf)
}

/// Loads the verified chain ORT by path first: GenAI opens ORT by bare name and then reuses this one instead.
fn preload_chain_ort() -> Result<(), String> {
    static ORT: OnceLock<Result<libloading::Library, String>> = OnceLock::new();
    ORT.get_or_init(|| {
        let path = kataglyphis_core::ort_dylib::chain_ort_path()?;
        // SAFETY: ORT's initialisers run here and make no assumption about the loading program.
        unsafe { libloading::Library::new(&path) }.map_err(|e| format!("{}: {e}", path.display()))
    })
    .as_ref()
    .map(|_| ())
    .map_err(Clone::clone)
}

fn api() -> Result<&'static Api, TextError> {
    static API: OnceLock<Result<Api, String>> = OnceLock::new();
    API.get_or_init(|| {
        preload_chain_ort()?;
        let exe_dir = std::env::current_exe()
            .ok()
            .and_then(|p| p.parent().map(Path::to_path_buf));
        let root = std::env::var_os("ONNX_GENAI_ROOT")
            .filter(|v| !v.is_empty())
            .map(PathBuf::from);
        let candidates =
            library_candidates(exe_dir.as_deref(), module_dir().as_deref(), root.as_deref());
        let Some(path) = candidates.iter().find(|c| c.is_file()) else {
            let tried: Vec<String> = candidates.iter().map(|c| c.display().to_string()).collect();
            return Err(format!(
                "no {LIBRARY} in {}; ONNX_GENAI_ROOT names the chain install",
                tried.join(", ")
            ));
        };
        verify_chain_build(path)?;
        // SAFETY: GenAI's initialisers run here and make no assumption about the loading program.
        let library = unsafe { libloading::Library::new(path) }
            .map_err(|e| format!("{}: {e}", path.display()))?;
        Api::bind(library)
    })
    .as_ref()
    .map_err(|e| TextError::LibraryUnavailable(e.clone()))
}

/// A GenAI handle released by its destroy function when it goes out of scope.
struct Owned {
    handle: Handle,
    destroy: unsafe extern "C" fn(Handle),
}

impl Owned {
    fn new(handle: Handle, destroy: unsafe extern "C" fn(Handle)) -> Self {
        Self { handle, destroy }
    }
}

impl Drop for Owned {
    fn drop(&mut self) {
        if !self.handle.is_null() {
            // SAFETY: the handle came from the matching create call and is released once.
            unsafe { (self.destroy)(self.handle) };
        }
    }
}

fn c_string(text: &str, what: &str) -> Result<CString, TextError> {
    CString::new(text).map_err(|_| TextError::InvalidOptions(format!("{what} contains a NUL byte")))
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Provider {
    #[default]
    Cpu,
    Cuda,
    DirectMl,
    /// AMD's plugin module, which GenAI appends by its registered name.
    MigraphX,
}

impl std::str::FromStr for Provider {
    type Err = TextError;

    /// `cpu` (or nothing), `cuda`, `dml` or `migraphx`; any other name is refused, never taken for the CPU.
    fn from_str(name: &str) -> Result<Self, TextError> {
        match name {
            "" | "cpu" => Ok(Self::Cpu),
            "cuda" => Ok(Self::Cuda),
            "dml" => Ok(Self::DirectMl),
            "migraphx" => Ok(Self::MigraphX),
            other => Err(TextError::ProviderUnavailable(format!(
                "'{other}' is not cpu, cuda, dml or migraphx"
            ))),
        }
    }
}

impl Provider {
    fn name(self) -> Option<&'static CStr> {
        match self {
            Self::Cpu => None,
            Self::Cuda => Some(c"cuda"),
            Self::DirectMl => Some(c"dml"),
            Self::MigraphX => Some(c"MIGraphX"),
        }
    }

    /// The options a load sets on the provider: AMD's factory takes the card from `device_id`, not from the device.
    fn options(self) -> &'static [(&'static CStr, &'static CStr)] {
        match self {
            Self::MigraphX => &[(c"device_id", c"0")],
            Self::Cpu | Self::Cuda | Self::DirectMl => &[],
        }
    }

    /// The plugin registration name the process's ONNX Runtime must know before GenAI appends this provider.
    pub fn plugin(self) -> Option<&'static str> {
        match self {
            // GenAI's "cuda" takes the registered plugin; unregistered, it asks the module for the old bridge, which it lacks.
            Self::Cuda => Some("CUDAExecutionProvider"),
            Self::MigraphX => Some("MIGraphX"),
            Self::Cpu | Self::DirectMl => None,
        }
    }
}

/// Registers a plugin module by its registration name in the process's ONNX Runtime environment, which GenAI shares.
pub type PluginRegistrar = fn(&str) -> Result<(), String>;

static PLUGIN_REGISTRAR: OnceLock<PluginRegistrar> = OnceLock::new();

/// The host's registrar, set once: this crate links no ONNX Runtime of its own, so the host's registry registers.
pub fn set_plugin_registrar(registrar: PluginRegistrar) {
    // Every host of the process names the same registry, so the first one stays.
    let _ = PLUGIN_REGISTRAR.set(registrar);
}

/// Registers `provider`'s plugin before a load names it; a refusal refuses the provider, never runs the CPU instead.
pub fn register_plugin(
    provider: Provider,
    registrar: Option<PluginRegistrar>,
) -> Result<(), TextError> {
    let Some(name) = provider.plugin() else {
        return Ok(());
    };
    // Without one, a host such as AccelerANTgine's engine registered the module itself, or GenAI refuses the name.
    let Some(register) = registrar else {
        return Ok(());
    };
    register(name).map_err(|reason| TextError::ProviderUnavailable(format!("{name}: {reason}")))
}

/// What generation sets on GenAI's generator parameters; a test records the calls without the library.
pub(crate) trait SearchParams {
    fn set_bool(&mut self, name: &'static CStr, value: bool) -> Result<(), TextError>;
    fn set_number(&mut self, name: &'static CStr, value: f64) -> Result<(), TextError>;
    fn set_guidance(&mut self, kind: &'static CStr, data: &CStr) -> Result<(), TextError>;
}

/// The search options and guidance of one generation: greedy unless the temperature is above 0.
pub(crate) fn configure(
    params: &mut dyn SearchParams,
    max_length: usize,
    options: &GenerationOptions,
) -> Result<(), TextError> {
    let sample = options.temperature > 0.0;
    params.set_bool(c"do_sample", sample)?;
    params.set_number(c"max_length", max_length as f64)?;
    if sample {
        params.set_number(c"temperature", options.temperature)?;
        params.set_number(c"top_p", options.top_p)?;
        params.set_number(c"top_k", f64::from(options.top_k))?;
    }
    if let Some(seed) = options.seed {
        params.set_number(c"random_seed", f64::from(seed))?;
    }
    if let Some(schema) = &options.json_schema {
        params.set_guidance(c"json_schema", &c_string(schema, "json_schema")?)?;
    }
    // llguidance holds a forced reply to one call's JSON; check_request refused a schema beside it.
    if forces_call(options) {
        let schema = forced_call_schema(&options.tools, &options.tool_choice).to_string();
        params.set_guidance(c"json_schema", &c_string(&schema, "the tool call schema")?)?;
    }
    Ok(())
}

/// The error of a refused generator: [`TextError::JsonSchemaUnsupported`] when this build has no llguidance.
pub fn generator_error(message: String) -> TextError {
    if message.contains(NO_GUIDANCE) {
        TextError::JsonSchemaUnsupported(message)
    } else {
        TextError::GenerationFailed(message)
    }
}

struct GenaiParams {
    api: &'static Api,
    handle: Handle,
}

impl SearchParams for GenaiParams {
    fn set_bool(&mut self, name: &'static CStr, value: bool) -> Result<(), TextError> {
        let api = self.api;
        // SAFETY: the params handle is live and the name is a static C string.
        api.check(
            unsafe { (api.set_search_bool)(self.handle, name.as_ptr(), value) },
            "search option",
        )
        .map_err(TextError::InvalidOptions)
    }

    fn set_number(&mut self, name: &'static CStr, value: f64) -> Result<(), TextError> {
        let api = self.api;
        // SAFETY: the params handle is live and the name is a static C string.
        api.check(
            unsafe { (api.set_search_number)(self.handle, name.as_ptr(), value) },
            "search option",
        )
        .map_err(TextError::InvalidOptions)
    }

    fn set_guidance(&mut self, kind: &'static CStr, data: &CStr) -> Result<(), TextError> {
        let api = self.api;
        let Some(set_guidance) = api.set_guidance else {
            return Err(TextError::JsonSchemaUnsupported(
                "this GenAI has no OgaGeneratorParamsSetGuidance".into(),
            ));
        };
        // SAFETY: the params handle is live and both strings are NUL-terminated for the call.
        api.check(
            unsafe { set_guidance(self.handle, kind.as_ptr(), data.as_ptr(), false) },
            "guidance",
        )
        .map_err(generator_error)
    }
}

/// One text's embedding from its `[1, tokens, hidden]` hidden states: the mean over its tokens, at unit length.
pub fn pool_hidden_states(
    data: &[f32],
    shape: &[i64],
    tokens: usize,
) -> Result<Vec<f32>, TextError> {
    let wrong = || {
        TextError::GenerationFailed(format!(
            "hidden_states of shape {shape:?} with {} values for {tokens} tokens",
            data.len()
        ))
    };
    let &[1, sequence, hidden] = shape else {
        return Err(wrong());
    };
    let (Ok(sequence), Ok(hidden)) = (usize::try_from(sequence), usize::try_from(hidden)) else {
        return Err(wrong());
    };
    if sequence != tokens || tokens == 0 || hidden == 0 || data.len() != tokens * hidden {
        return Err(wrong());
    }
    let mut mean = vec![0.0_f32; hidden];
    for row in data.chunks_exact(hidden) {
        for (sum, value) in mean.iter_mut().zip(row) {
            *sum += value;
        }
    }
    unit_length(mean).ok_or_else(|| {
        TextError::GenerationFailed("the hidden states have no direction to embed".into())
    })
}

/// The error of a missing output: [`TextError::EmbeddingsUnsupported`] names the export option that adds it.
pub fn hidden_states_error(message: String) -> TextError {
    if message.contains("was not found") {
        TextError::EmbeddingsUnsupported(format!(
            "{message} Export the model with --extra_options include_hidden_states=true."
        ))
    } else {
        TextError::GenerationFailed(message)
    }
}

/// One GenAI model directory, loaded once; `generate` takes it exclusively.
pub struct GenaiGenerator {
    /// The generation [`Self::start`] began and [`Self::pull`] decodes; declared first, so it goes before the model.
    turn: Option<Turn>,
    api: &'static Api,
    tokenizer: Owned,
    model: Owned,
    eos_tokens: Vec<i32>,
    /// `genai_config.json`'s `context_length`, 0 when it names none.
    context_tokens: usize,
    /// The model's chat template when it reads `enable_thinking`, which GenAI's C API cannot pass.
    thinking_template: Option<String>,
    /// The last greedy generator; a turn that extends what it holds appends only the rest.
    live: Option<Live>,
}

/// A generator kept between greedy turns, every token it holds and the length it was made for.
struct Live {
    generator: Owned,
    ids: Vec<i32>,
    room: usize,
}

/// A load's decoder threads without a count: the text rule of the usable CPUs, or none if the model names its own.
pub fn default_text_threads(model_dir: &Path) -> Option<u32> {
    let names_its_own = std::fs::read_to_string(model_dir.join("genai_config.json"))
        .ok()
        .and_then(|text| serde_json::from_str::<serde_json::Value>(&text).ok())
        .is_some_and(|config| {
            config
                .pointer("/model/decoder/session_options/intra_op_num_threads")
                .is_some()
        });
    if names_its_own {
        return None;
    }
    let usable = kataglyphis_core::config::usable_cpus();
    u32::try_from(kataglyphis_core::config::text_threads(usable)).ok()
}

/// The GenAI config overlay that holds the decoder session to `threads` intra-op threads.
pub fn thread_overlay(threads: u32) -> String {
    serde_json::json!({ "model": { "decoder": { "session_options": { "intra_op_num_threads": threads } } } })
        .to_string()
}

/// Sampling and guidance carry state a continued generator would not reset, so only a greedy turn continues one.
fn continues(options: &GenerationOptions) -> bool {
    options.temperature <= 0.0 && options.json_schema.is_none() && !forces_call(options)
}

/// The turn's token budget as a length.
fn budget(options: &GenerationOptions) -> usize {
    usize::try_from(options.max_new_tokens).unwrap_or(usize::MAX)
}

/// The template GenAI renders without one given (`chat_template.jinja`, else `tokenizer_config.json`'s), kept only
/// when it reads `enable_thinking`.
fn thinking_template(model_dir: &Path) -> Option<String> {
    let template = std::fs::read_to_string(model_dir.join("chat_template.jinja"))
        .ok()
        .or_else(|| {
            let text = std::fs::read_to_string(model_dir.join("tokenizer_config.json")).ok()?;
            let config: serde_json::Value = serde_json::from_str(&text).ok()?;
            config["chat_template"].as_str().map(str::to_owned)
        })?;
    template.contains("enable_thinking").then_some(template)
}

/// `template` rendering as with `enable_thinking` passed; GenAI's engine keeps a top-level `set`.
fn with_thinking(template: &str, enable_thinking: bool) -> String {
    format!("{{%- set enable_thinking = {enable_thinking} %}}{template}")
}

/// `genai_config.json`'s `model.context_length`, or 0: then a greedy generator is not capped by it.
fn context_length(model_dir: &Path) -> usize {
    std::fs::read_to_string(model_dir.join("genai_config.json"))
        .ok()
        .and_then(|text| serde_json::from_str::<serde_json::Value>(&text).ok())
        .and_then(|config| config.pointer("/model/context_length")?.as_u64())
        .and_then(|length| usize::try_from(length).ok())
        .unwrap_or(0)
}

// SAFETY: the handles are only touched through &mut self, and GenAI's model and tokenizer are not tied to a thread.
unsafe impl Send for GenaiGenerator {}

impl GenaiGenerator {
    /// Whether the chain GenAI is found, verified and bound here; the first call loads it.
    pub fn library_available() -> bool {
        api().is_ok()
    }

    pub fn load(model_dir: &Path, provider: Provider) -> Result<Self, TextError> {
        Self::load_with(model_dir, provider, None)
    }

    /// The GenAI config for `model_dir` on `provider`, its decoder held to `threads` intra-op threads when given.
    fn open_config(
        api: &'static Api,
        model_dir: &Path,
        provider: Provider,
        threads: Option<u32>,
    ) -> Result<Owned, TextError> {
        let dir = c_string(&model_dir.to_string_lossy(), "the model path")?;
        let mut raw = std::ptr::null_mut();
        // SAFETY: valid C string and out pointer; the result is checked before raw is used.
        api.check(
            unsafe { (api.create_config)(dir.as_ptr(), &mut raw) },
            "config",
        )
        .map_err(TextError::ModelLoadFailed)?;
        let config = Owned::new(raw, api.destroy_config);
        // SAFETY: config is a live handle from create_config.
        api.check(
            unsafe { (api.config_clear_providers)(config.handle) },
            "providers",
        )
        .map_err(TextError::ProviderUnavailable)?;
        if let Some(name) = provider.name() {
            // SAFETY: config is live and name is a static C string.
            api.check(
                unsafe { (api.config_append_provider)(config.handle, name.as_ptr()) },
                "provider",
            )
            .map_err(TextError::ProviderUnavailable)?;
            for (key, value) in provider.options() {
                // SAFETY: config is live and every string is a static C string.
                api.check(
                    unsafe {
                        (api.config_set_provider_option)(
                            config.handle,
                            name.as_ptr(),
                            key.as_ptr(),
                            value.as_ptr(),
                        )
                    },
                    "provider option",
                )
                .map_err(TextError::ProviderUnavailable)?;
            }
        }
        // Without a count, the text rule where this GenAI can take one and the model names none of its own.
        let threads = threads.or_else(|| {
            api.config_overlay
                .and_then(|_| default_text_threads(model_dir))
        });
        if let Some(threads) = threads {
            let overlay = api.config_overlay.ok_or_else(|| {
                TextError::ModelLoadFailed(
                    "this GenAI has no OgaConfigOverlay to set a thread count".into(),
                )
            })?;
            let json = c_string(&thread_overlay(threads), "the thread overlay")?;
            // SAFETY: config is live and json is a NUL-terminated string.
            api.check(
                unsafe { overlay(config.handle, json.as_ptr()) },
                "thread overlay",
            )
            .map_err(TextError::ModelLoadFailed)?;
        }
        Ok(config)
    }

    /// [`Self::load`], the decoder held to `threads` intra-op threads when given (ObservANT's `llm_threads`).
    pub fn load_with(
        model_dir: &Path,
        provider: Provider,
        threads: Option<u32>,
    ) -> Result<Self, TextError> {
        // First, so a GenAI not loaded yet reuses the ONNX Runtime the registry loaded instead of finding its own.
        register_plugin(provider, PLUGIN_REGISTRAR.get().copied())?;
        let api = api()?;
        let config = Self::open_config(api, model_dir, provider, threads)?;
        let mut raw_model = std::ptr::null_mut();
        // SAFETY: config is live; the out pointer is checked through the status.
        api.check(
            unsafe { (api.create_model_from_config)(config.handle, &mut raw_model) },
            "model",
        )
        .map_err(TextError::ModelLoadFailed)?;
        let model = Owned::new(raw_model, api.destroy_model);
        let mut raw_tokenizer = std::ptr::null_mut();
        // SAFETY: model is live.
        api.check(
            unsafe { (api.create_tokenizer)(model.handle, &mut raw_tokenizer) },
            "tokenizer",
        )
        .map_err(TextError::TokenizerFailed)?;
        let tokenizer = Owned::new(raw_tokenizer, api.destroy_tokenizer);
        let (mut ids, mut count) = (std::ptr::null(), 0usize);
        // SAFETY: tokenizer is live; GenAI owns the returned array for the tokenizer's lifetime.
        api.check(
            unsafe { (api.tokenizer_get_eos_token_ids)(tokenizer.handle, &mut ids, &mut count) },
            "end tokens",
        )
        .map_err(TextError::TokenizerFailed)?;
        let eos_tokens = if count == 0 {
            Vec::new()
        } else {
            // SAFETY: ids points to count tokens while the tokenizer lives, which it does here.
            unsafe { std::slice::from_raw_parts(ids, count) }.to_vec()
        };
        Ok(Self {
            turn: None,
            api,
            tokenizer,
            model,
            eos_tokens,
            context_tokens: context_length(model_dir),
            thinking_template: thinking_template(model_dir),
            live: None,
        })
    }

    /// The prompt's text: `messages` and `tools` through the chat template, which opens the model's turn.
    fn render(
        &self,
        messages: &[ChatMessage],
        tools: Option<&str>,
        enable_thinking: Option<bool>,
    ) -> Result<CString, TextError> {
        let api = self.api;
        // The template's output is read up to its first NUL, so one in a message would cut the prompt short.
        if messages
            .iter()
            .any(|m| m.content.contains('\0') || m.role.contains('\0'))
        {
            return Err(TextError::InvalidOptions(
                "a message contains a NUL byte".into(),
            ));
        }
        let chat = c_string(&messages_json(messages).to_string(), "a message")?;
        let tools = tools.map(|t| c_string(t, "the tools")).transpose()?;
        let template = match (enable_thinking, &self.thinking_template) {
            (Some(on), Some(template)) => {
                Some(c_string(&with_thinking(template, on), "the chat template")?)
            }
            _ => None,
        };
        let mut templated = std::ptr::null();
        // SAFETY: tokenizer, chat, tools and template are live; a null template selects the model's own, null tools none.
        api.check(
            unsafe {
                (api.tokenizer_apply_chat_template)(
                    self.tokenizer.handle,
                    template.as_ref().map_or(std::ptr::null(), |t| t.as_ptr()),
                    chat.as_ptr(),
                    tools.as_ref().map_or(std::ptr::null(), |t| t.as_ptr()),
                    true,
                    &mut templated,
                )
            },
            "chat template",
        )
        .map_err(TextError::ChatTemplateFailed)?;
        // SAFETY: on success GenAI returns a NUL-terminated string this code destroys here, exactly once.
        Ok(unsafe {
            let text = CStr::from_ptr(templated).to_owned();
            (api.destroy_string)(templated);
            text
        })
    }

    fn encode(&self, text: &CStr) -> Result<Owned, TextError> {
        let api = self.api;
        let mut raw = std::ptr::null_mut();
        // SAFETY: plain out pointer.
        api.check(unsafe { (api.create_sequences)(&mut raw) }, "sequences")
            .map_err(TextError::EncodeFailed)?;
        let sequences = Owned::new(raw, api.destroy_sequences);
        // SAFETY: tokenizer, text and sequences are live.
        api.check(
            unsafe {
                (api.tokenizer_encode)(self.tokenizer.handle, text.as_ptr(), sequences.handle)
            },
            "encode",
        )
        .map_err(TextError::EncodeFailed)?;
        Ok(sequences)
    }

    /// One L2-normalised vector per text, in the order given; the model must have a `hidden_states` output.
    pub fn embed(&mut self, texts: &[String]) -> Result<Vec<Vec<f32>>, TextError> {
        if texts.is_empty() {
            return Err(TextError::InvalidOptions("no texts".into()));
        }
        texts.iter().map(|text| self.embed_one(text)).collect()
    }

    fn embed_one(&self, text: &str) -> Result<Vec<f32>, TextError> {
        let api = self.api;
        let encoded = self.encode(&c_string(text, "a text")?)?;
        // SAFETY: encoded is a live sequences handle holding one sequence.
        let tokens = unsafe { (api.sequences_get_sequence_count)(encoded.handle, 0) };
        if tokens == 0 {
            return Err(TextError::InvalidOptions(format!(
                "{text:?} encodes to no tokens"
            )));
        }
        // Appending the tokens runs the model over all of them, so no token is ever decoded.
        let options = GenerationOptions {
            max_new_tokens: 1,
            ..GenerationOptions::default()
        };
        let generator = self.generator(&encoded, tokens, &options)?;
        let mut raw = std::ptr::null_mut();
        // SAFETY: generator is live and the name is a static C string; the tensor is a copy this code owns.
        api.check(
            unsafe { (api.get_output)(generator.handle, HIDDEN_STATES.as_ptr(), &mut raw) },
            "hidden states",
        )
        .map_err(hidden_states_error)?;
        let tensor = Owned::new(raw, api.destroy_tensor);
        self.pool_tensor(&tensor, tokens)
    }

    fn pool_tensor(&self, tensor: &Owned, tokens: usize) -> Result<Vec<f32>, TextError> {
        let api = self.api;
        let failed = TextError::GenerationFailed;
        let (mut element, mut rank) = (0_i32, 0_usize);
        // SAFETY: tensor is live and both out pointers are valid for the call.
        api.check(
            unsafe { (api.tensor_get_type)(tensor.handle, &mut element) },
            "tensor type",
        )
        .and_then(|()| {
            api.check(
                unsafe { (api.tensor_get_shape_rank)(tensor.handle, &mut rank) },
                "tensor rank",
            )
        })
        .map_err(failed)?;
        if element != ELEMENT_FLOAT32 {
            return Err(TextError::EmbeddingsUnsupported(format!(
                "hidden_states has element type {element}, not 32-bit float"
            )));
        }
        let mut shape = vec![0_i64; rank];
        let mut data = std::ptr::null_mut();
        // SAFETY: shape holds rank values; GenAI owns data for the tensor's lifetime.
        api.check(
            unsafe { (api.tensor_get_shape)(tensor.handle, shape.as_mut_ptr(), rank) },
            "tensor shape",
        )
        .and_then(|()| {
            api.check(
                unsafe { (api.tensor_get_data)(tensor.handle, &mut data) },
                "tensor data",
            )
        })
        .map_err(failed)?;
        let values = shape
            .iter()
            .try_fold(1_usize, |n, &d| n.checked_mul(usize::try_from(d).ok()?))
            .filter(|_| !data.is_null())
            .ok_or_else(|| {
                TextError::GenerationFailed(format!("hidden_states has shape {shape:?}"))
            })?;
        // SAFETY: a float32 tensor of this shape holds `values` aligned floats, alive while `tensor` is.
        let floats = unsafe { std::slice::from_raw_parts(data.cast::<f32>(), values) };
        pool_hidden_states(floats, &shape, tokens)
    }

    fn generator(
        &self,
        prompt: &Owned,
        max_length: usize,
        options: &GenerationOptions,
    ) -> Result<Owned, TextError> {
        let api = self.api;
        let mut raw = std::ptr::null_mut();
        // SAFETY: model is live.
        api.check(
            unsafe { (api.create_generator_params)(self.model.handle, &mut raw) },
            "generator params",
        )
        .map_err(TextError::GenerationFailed)?;
        let params = Owned::new(raw, api.destroy_generator_params);
        configure(
            &mut GenaiParams {
                api,
                handle: params.handle,
            },
            max_length,
            options,
        )?;
        let mut raw_generator = std::ptr::null_mut();
        // SAFETY: model and params are live.
        api.check(
            unsafe { (api.create_generator)(self.model.handle, params.handle, &mut raw_generator) },
            "generator",
        )
        .map_err(generator_error)?;
        let generator = Owned::new(raw_generator, api.destroy_generator);
        // SAFETY: generator and prompt are live.
        api.check(
            unsafe { (api.append_token_sequences)(generator.handle, prompt.handle) },
            "prompt",
        )
        .map_err(TextError::GenerationFailed)?;
        Ok(generator)
    }

    fn next_token(
        &self,
        generator: Handle,
        stream: &Owned,
        result: &mut GenerationResult,
    ) -> Result<String, TextError> {
        let api = self.api;
        let (mut next, mut count) = (std::ptr::null(), 0usize);
        // SAFETY: generator is live.
        api.check(
            unsafe { (api.generate_next_token)(generator) },
            "next token",
        )
        .and_then(|()| {
            api.check(
                unsafe { (api.get_next_tokens)(generator, &mut next, &mut count) },
                "next tokens",
            )
        })
        .map_err(TextError::GenerationFailed)?;
        if count == 0 {
            return Err(TextError::GenerationFailed("no token was produced".into()));
        }
        // SAFETY: next points to count >= 1 tokens until the next generator call.
        let token = unsafe { *next };
        result.tokens.push(token);
        let mut piece = std::ptr::null();
        // SAFETY: stream is live; GenAI owns the returned piece until the next decode.
        api.check(
            unsafe { (api.tokenizer_stream_decode)(stream.handle, token, &mut piece) },
            "decode",
        )
        .map_err(TextError::TokenizerFailed)?;
        if piece.is_null() {
            return Ok(String::new());
        }
        // SAFETY: a non-null piece is NUL-terminated.
        Ok(unsafe { CStr::from_ptr(piece) }
            .to_string_lossy()
            .into_owned())
    }
}

impl GenaiGenerator {
    /// The live generator, rewound to what it shares with `ids` and fed the rest; `None` when it cannot take them.
    fn continue_live(&mut self, c: Continuation, ids: &[i32], needed: usize) -> Option<Handle> {
        let (handle, common, held) = {
            let live = self.live.as_ref()?;
            if ids.is_empty() || needed > live.room {
                return None;
            }
            // The last prompt token goes in again at least: the generator needs a new token to give its next logits.
            let common = live
                .ids
                .iter()
                .zip(&ids[..ids.len() - 1])
                .take_while(|(held, new)| held == new)
                .count();
            (live.generator.handle, common, live.ids.len())
        };
        let rest = &ids[common..];
        let api = self.api;
        // SAFETY: handle is the live generator, which holds `held` tokens; rest points to rest.len() ids.
        let fed = common > 0
            && (common == held
                || api
                    .check(unsafe { (c.rewind_to)(handle, common) }, "rewind")
                    .is_ok())
            && api
                .check(
                    unsafe { (c.append_tokens)(handle, rest.as_ptr(), rest.len()) },
                    "append",
                )
                .is_ok();
        if !fed {
            self.live = None;
            return None;
        }
        Some(handle)
    }

    /// The live generator continued, or a fresh one with room for this turn and [`TURN_HEADROOM`] more.
    fn greedy_generator(
        &mut self,
        c: Continuation,
        prompt: &Owned,
        prompt_tokens: usize,
        options: &GenerationOptions,
    ) -> Result<Handle, TextError> {
        // SAFETY: prompt is a live sequences handle; GenAI owns its ids until the handle goes.
        let data = unsafe { (c.sequence_data)(prompt.handle, 0) };
        let needed = prompt_tokens + budget(options);
        if !data.is_null() {
            // SAFETY: data points to the prompt's prompt_tokens ids.
            let ids = unsafe { std::slice::from_raw_parts(data, prompt_tokens) };
            if let Some(handle) = self.continue_live(c, ids, needed) {
                return Ok(handle);
            }
        }
        let mut room = needed + TURN_HEADROOM;
        if self.context_tokens > 0 {
            room = room.min(self.context_tokens.max(needed));
        }
        let generator = self.generator(prompt, room, options)?;
        let handle = generator.handle;
        self.live = Some(Live {
            generator,
            ids: Vec::new(),
            room,
        });
        Ok(handle)
    }

    /// Keeps every token the live generator now holds, the prompt and the reply.
    fn remember(&mut self, c: Continuation) {
        let held = self.live.as_ref().and_then(|live| {
            // SAFETY: the live generator is live; GenAI owns its ids until its next call.
            let data = unsafe { (c.held_data)(live.generator.handle, 0) };
            let count = unsafe { (c.held_count)(live.generator.handle, 0) };
            // SAFETY: a non-null data points to count ids.
            (!data.is_null()).then(|| unsafe { std::slice::from_raw_parts(data, count) }.to_vec())
        });
        match (held, self.live.as_mut()) {
            (Some(ids), Some(live)) => live.ids = ids,
            _ => self.live = None,
        }
    }

    /// A tokenizer stream for one reply's tokens.
    fn tokenizer_stream(&self) -> Result<Owned, TextError> {
        let api = self.api;
        let mut raw = std::ptr::null_mut();
        // SAFETY: tokenizer is live.
        api.check(
            unsafe { (api.create_tokenizer_stream)(self.tokenizer.handle, &mut raw) },
            "tokenizer stream",
        )
        .map_err(TextError::TokenizerFailed)?;
        Ok(Owned::new(raw, api.destroy_tokenizer_stream))
    }

    fn is_done(&self, generator: Handle) -> bool {
        // SAFETY: a turn's generator lives as long as the turn.
        unsafe { (self.api.is_done)(generator) }
    }

    /// Checks the request, puts its prompt into a generator and opens the stream its reply decodes through.
    fn begin(
        &mut self,
        messages: &[ChatMessage],
        options: &GenerationOptions,
        cancel: &CancelToken,
    ) -> Result<Turn, TextError> {
        check_request(messages, options)?;
        cancel.reset();
        // The clock starts before the prompt goes in, so the first token's time includes the prefill.
        let start = Instant::now();
        let tools = template_tools(options);
        let render = |messages: &[ChatMessage]| {
            self.render(messages, tools.as_deref(), options.enable_thinking)
        };
        let text = render(messages)?;
        let reply = ReplyStream::to_prompt(options, messages, &text.to_string_lossy(), |others| {
            render(others).map(|text| text.to_string_lossy().into_owned())
        })?;
        let prompt = self.encode(&text)?;
        // SAFETY: prompt is a live sequences handle holding one sequence.
        let prompt_tokens = unsafe { (self.api.sequences_get_sequence_count)(prompt.handle, 0) };
        let needed = prompt_tokens + budget(options);
        // Refused on every path, greedy or sampled, as AccelerANTgine refuses it (owner D7, hub CON288).
        if self.context_tokens > 0 && needed > self.context_tokens {
            return Err(TextError::ContextLengthExceeded(format!(
                "{prompt_tokens} prompt tokens and max_new_tokens {} pass the context of {}",
                options.max_new_tokens, self.context_tokens
            )));
        }
        let continuation = self.api.continuation.filter(|_| continues(options));
        let (generator, fresh) = match continuation {
            Some(c) => (
                self.greedy_generator(c, &prompt, prompt_tokens, options)?,
                None,
            ),
            None => {
                let fresh = self.generator(&prompt, needed, options)?;
                (fresh.handle, Some(fresh))
            }
        };
        let stream = match self.tokenizer_stream() {
            Ok(stream) => stream,
            Err(e) => {
                if continuation.is_some() {
                    self.live = None;
                }
                return Err(e);
            }
        };
        Ok(Turn {
            stream,
            _fresh: fresh,
            generator,
            continuation,
            budget: budget(options),
            deadline: options
                .max_millis
                .map(|millis| start + std::time::Duration::from_millis(millis)),
            cancel: cancel.clone(),
            reply,
            result: GenerationResult {
                text: String::new(),
                tokens: Vec::new(),
                finish_reason: FinishReason::Length,
                prompt_tokens,
                completion_tokens: 0,
                time_to_first_token_ms: 0.0,
                decode_tokens_per_second: 0.0,
                thinking_chars: 0,
                thinking: String::new(),
                tool_calls: Vec::new(),
                server_reason: None,
            },
            start,
            first: start,
        })
    }

    /// Decodes the turn's next token into its answer; false once the turn has ended, by its budget, the model's end
    /// token, a cancel or a stop string.
    fn step(&self, turn: &mut Turn, on_text: &mut dyn FnMut(&str)) -> Result<bool, TextError> {
        // A greedy generator has room past this turn's budget, so the budget ends the turn, not only the generator.
        if turn.result.tokens.len() >= turn.budget || self.is_done(turn.generator) {
            return Ok(false);
        }
        if turn.cancel.is_cancelled() {
            turn.result.finish_reason = FinishReason::Cancelled;
            return Ok(false);
        }
        // Ends as a length budget does: `end` names it length unless the last token was the model's end.
        if turn
            .deadline
            .is_some_and(|deadline| Instant::now() >= deadline)
        {
            return Ok(false);
        }
        // A piece that ends inside a UTF-8 character stays in the stream until it is complete.
        let piece = self.next_token(turn.generator, &turn.stream, &mut turn.result)?;
        if turn.result.tokens.len() == 1 {
            turn.first = Instant::now();
        }
        Ok(!turn.reply.push(&piece, on_text))
    }

    fn run(&self, turn: &mut Turn, on_text: &mut dyn FnMut(&str)) -> Result<(), TextError> {
        while self.step(turn, on_text)? {}
        Ok(())
    }

    /// Ends a turn that decoded to its end: keeps the live generator's tokens, shows what the answer held back and
    /// sets the finish reason and the figures.
    fn end(&mut self, turn: Turn, on_text: &mut dyn FnMut(&str)) -> GenerationResult {
        let Turn {
            continuation,
            reply,
            mut result,
            start,
            first,
            ..
        } = turn;
        if let Some(c) = continuation {
            self.remember(c);
        }
        let stopped = result
            .tokens
            .last()
            .is_some_and(|t| self.eos_tokens.contains(t));
        reply.finish(&mut result, stopped, on_text);
        result.completion_tokens = result.tokens.len();
        if !result.tokens.is_empty() {
            result.time_to_first_token_ms = first.duration_since(start).as_secs_f64() * 1000.0;
        }
        result.decode_tokens_per_second =
            decode_rate(result.tokens.len(), first.elapsed().as_secs_f64());
        result
    }

    /// Drops a turn that did not reach its end: its generator holds tokens the live record does not know.
    fn forget(&mut self, turn: Turn) {
        if turn.continuation.is_some() {
            self.live = None;
        }
    }

    /// Starts a generation that [`Self::pull`] decodes on the caller's thread, for a caller that cannot hand over an
    /// `on_text`, such as a C++ engine through a bridge; it drops one left unfinished. A `cancel` ends the generation
    /// at the next pull, before its next token.
    pub fn start(
        &mut self,
        messages: &[ChatMessage],
        options: &GenerationOptions,
        cancel: &CancelToken,
    ) -> Result<(), TextError> {
        if let Some(left) = self.turn.take() {
            self.forget(left);
        }
        self.turn = Some(self.begin(messages, options, cancel)?);
        Ok(())
    }

    /// Decodes to the answer's next text, or to the generation's end, whose result it then carries with the text held
    /// back until then. A failure ends the generation; a pull without one is `GenerationFailed`.
    pub fn pull(&mut self) -> Result<Pulled, TextError> {
        let Some(mut turn) = self.turn.take() else {
            return Err(TextError::GenerationFailed(
                "no generation is running; start one first".into(),
            ));
        };
        loop {
            let mut text = String::new();
            let stepped = self.step(&mut turn, &mut |shown| text.push_str(shown));
            match stepped {
                Ok(true) if text.is_empty() => {}
                Ok(true) => {
                    self.turn = Some(turn);
                    return Ok(Pulled { text, done: None });
                }
                Ok(false) => {
                    let done = self.end(turn, &mut |shown| text.push_str(shown));
                    return Ok(Pulled {
                        text,
                        done: Some(done),
                    });
                }
                Err(e) => {
                    self.forget(turn);
                    return Err(e);
                }
            }
        }
    }
}

/// One generation under way: its prompt in a generator, its reply decoded a token per step.
struct Turn {
    /// Declared first, so it is released before the generator it decodes for.
    stream: Owned,
    /// The generator when it is not the live one, which [`GenaiGenerator`] keeps.
    _fresh: Option<Owned>,
    generator: Handle,
    continuation: Option<Continuation>,
    budget: usize,
    /// The options' `max_millis` from the turn's start.
    deadline: Option<Instant>,
    cancel: CancelToken,
    reply: ReplyStream,
    result: GenerationResult,
    start: Instant,
    first: Instant,
}

/// What one [`GenaiGenerator::pull`] gives: the answer's next text, and once the generation has ended its result.
#[derive(Debug, Clone, PartialEq)]
pub struct Pulled {
    /// Answer text not given before; empty only on a last pull that had none left.
    pub text: String,
    pub done: Option<GenerationResult>,
}

impl TextBackend for GenaiGenerator {
    fn generate(
        &mut self,
        messages: &[ChatMessage],
        options: &GenerationOptions,
        cancel: &CancelToken,
        on_text: &mut dyn FnMut(&str),
    ) -> Result<GenerationResult, TextError> {
        if let Some(left) = self.turn.take() {
            self.forget(left);
        }
        let mut turn = self.begin(messages, options, cancel)?;
        match self.run(&mut turn, on_text) {
            Ok(()) => Ok(self.end(turn, on_text)),
            Err(e) => {
                self.forget(turn);
                Err(e)
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_a_template_that_reads_enable_thinking_is_kept_and_the_switch_goes_before_it() {
        let dir = tempfile::tempdir().unwrap();
        assert_eq!(thinking_template(dir.path()), None);
        let reads = "{% if enable_thinking %}x{% endif %}";
        std::fs::write(
            dir.path().join("tokenizer_config.json"),
            serde_json::json!({ "chat_template": reads }).to_string(),
        )
        .unwrap();
        assert_eq!(thinking_template(dir.path()).as_deref(), Some(reads));
        std::fs::write(dir.path().join("chat_template.jinja"), "{{ messages }}").unwrap();
        assert_eq!(
            thinking_template(dir.path()),
            None,
            "the .jinja comes first"
        );
        assert_eq!(
            with_thinking("T", false),
            "{%- set enable_thinking = false %}T"
        );
    }

    #[test]
    fn the_library_is_looked_for_beside_the_exe_then_in_the_chain_install() {
        let candidates =
            library_candidates(Some(Path::new("/app")), None, Some(Path::new("/genai")));
        assert_eq!(candidates.first(), Some(&Path::new("/app").join(LIBRARY)));
        assert_eq!(candidates[1], Path::new("/genai").join("bin").join(LIBRARY));
        assert_eq!(candidates[2], Path::new("/genai").join("lib").join(LIBRARY));
    }

    /// Owner D17: a Python host's library ships GenAI beside it, where the interpreter's directory has none.
    #[test]
    fn the_library_is_looked_for_beside_the_loaded_library_after_the_exe() {
        let (exe, module) = (Path::new("/usr/bin"), Path::new("/site/pkg"));
        let candidates = library_candidates(Some(exe), Some(module), Some(Path::new("/genai")));
        assert_eq!(candidates[..2], [exe.join(LIBRARY), module.join(LIBRARY)]);
        assert_eq!(candidates[2], Path::new("/genai").join("bin").join(LIBRARY));
        let wheel = Path::new("/site/onnxruntime_genai").join(LIBRARY);
        assert_eq!(candidates.last(), Some(&wheel));
        let same = library_candidates(Some(exe), Some(exe), None);
        assert_eq!(same.iter().filter(|c| **c == exe.join(LIBRARY)).count(), 1);
    }

    #[test]
    fn this_code_runs_from_the_test_executables_directory() {
        let exe = std::env::current_exe().unwrap().canonicalize().unwrap();
        assert_eq!(module_dir().as_deref(), exe.parent());
    }

    #[test]
    fn genai_words_wait_for_one_take_on_their_thread() {
        assert_eq!(take_genai_failure(), None);
        GENAI_FAILURE.with_borrow_mut(|last| *last = Some("model: broken".into()));
        let elsewhere = std::thread::spawn(take_genai_failure).join().unwrap();
        assert_eq!(elsewhere, None);
        assert_eq!(take_genai_failure().as_deref(), Some("model: broken"));
        assert_eq!(take_genai_failure(), None);
    }

    #[test]
    fn no_candidate_is_a_bare_name_the_loader_would_search() {
        for candidates in [
            library_candidates(None, None, None),
            library_candidates(
                Some(&std::env::temp_dir().join("app")),
                module_dir().as_deref(),
                None,
            ),
        ] {
            assert!(
                candidates
                    .iter()
                    .all(|c| c.is_absolute() && c.ends_with(LIBRARY)),
                "{candidates:?}"
            );
        }
    }

    #[test]
    fn the_marker_matches_across_case_and_separators() {
        assert!(embeds_marker(
            b"x C:/TEMP/onnx-genai-src/build/y",
            r"C:\temp\onnx-genai-src\build\"
        ));
        assert!(embeds_marker(
            b"/opt/onnxruntime-genai/build/Linux",
            "/opt/onnxruntime-genai/build/"
        ));
        assert!(!embeds_marker(
            b"/opt/onnxruntime/build/",
            "/opt/onnxruntime-genai/build/"
        ));
    }

    #[test]
    fn a_copy_built_elsewhere_is_refused() {
        let dir = std::env::temp_dir().join(format!("oxidant-genai-verify-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let foreign = dir.join(LIBRARY);
        std::fs::write(
            &foreign,
            b"\x7fELF built in /home/runner/work/onnxruntime-genai",
        )
        .unwrap();
        let refused = verify_chain_build(&foreign).unwrap_err();
        assert!(
            refused.contains("not the family's chain-built GenAI"),
            "{refused}"
        );
        std::fs::write(&foreign, format!("\x7fELF {CHAIN_BUILD_MARKER}_deps")).unwrap();
        assert_eq!(verify_chain_build(&foreign), Ok(()));
        assert!(verify_chain_build(&dir.join("absent"))
            .unwrap_err()
            .contains("cannot read"));
        std::fs::remove_dir_all(&dir).unwrap();
    }

    /// Records each call as GenAI would receive it.
    #[derive(Default)]
    struct Recorder(Vec<String>);

    impl SearchParams for Recorder {
        fn set_bool(&mut self, name: &'static CStr, value: bool) -> Result<(), TextError> {
            self.0.push(format!("{}={value}", name.to_string_lossy()));
            Ok(())
        }

        fn set_number(&mut self, name: &'static CStr, value: f64) -> Result<(), TextError> {
            self.0.push(format!("{}={value}", name.to_string_lossy()));
            Ok(())
        }

        fn set_guidance(&mut self, kind: &'static CStr, data: &CStr) -> Result<(), TextError> {
            self.0.push(format!(
                "guidance {}={}",
                kind.to_string_lossy(),
                data.to_string_lossy()
            ));
            Ok(())
        }
    }

    fn recorded(options: &GenerationOptions) -> Vec<String> {
        let mut recorder = Recorder::default();
        configure(&mut recorder, 3 + budget(options), options).unwrap();
        recorder.0
    }

    #[test]
    fn the_thread_overlay_holds_the_decoder_session() {
        let overlay: serde_json::Value = serde_json::from_str(&thread_overlay(2)).unwrap();
        assert_eq!(
            overlay,
            serde_json::json!({ "model": { "decoder": { "session_options": { "intra_op_num_threads": 2 } } } })
        );
    }

    #[test]
    fn temperature_zero_decodes_greedily_without_sampling_options() {
        assert_eq!(
            recorded(&GenerationOptions {
                max_new_tokens: 4,
                ..GenerationOptions::default()
            }),
            ["do_sample=false", "max_length=7"]
        );
    }

    #[test]
    fn a_temperature_samples_with_the_seed_genai_reads() {
        let options = GenerationOptions {
            max_new_tokens: 4,
            temperature: 1.0,
            top_p: 0.5,
            top_k: 0,
            seed: Some(7),
            ..GenerationOptions::default()
        };
        assert_eq!(
            recorded(&options),
            [
                "do_sample=true",
                "max_length=7",
                "temperature=1",
                "top_p=0.5",
                "top_k=0",
                "random_seed=7"
            ]
        );
    }

    #[test]
    fn a_schema_reaches_genai_as_json_schema_guidance() {
        let options = GenerationOptions {
            json_schema: Some(r#"{"type":"object"}"#.into()),
            ..GenerationOptions::default()
        };
        assert_eq!(
            recorded(&options).last().map(String::as_str),
            Some(r#"guidance json_schema={"type":"object"}"#)
        );
    }

    #[test]
    fn a_forced_call_reaches_genai_as_the_calls_schema_and_auto_as_none() {
        let pick = crate::ToolSpec {
            name: "pick".into(),
            parameters: r#"{"type":"object"}"#.into(),
            ..crate::ToolSpec::default()
        };
        let forced = GenerationOptions {
            tools: vec![pick.clone()],
            tool_choice: crate::ToolChoice::Required,
            ..GenerationOptions::default()
        };
        let guidance = recorded(&forced).pop().unwrap();
        assert!(
            guidance.starts_with("guidance json_schema=") && guidance.contains(r#""const":"pick""#),
            "{guidance}"
        );
        assert!(!continues(&forced), "guidance state cannot continue");
        let auto = GenerationOptions {
            tools: vec![pick],
            ..GenerationOptions::default()
        };
        assert!(!recorded(&auto).iter().any(|c| c.starts_with("guidance")));
        assert!(template_tools(&auto).is_some_and(|t| t.contains("pick")));
        let none = GenerationOptions {
            tool_choice: crate::ToolChoice::None,
            ..auto
        };
        assert_eq!(template_tools(&none), None);
    }

    #[test]
    fn a_held_reply_shows_the_text_before_a_call_and_ends_in_the_call() {
        let options = GenerationOptions {
            tools: vec![crate::ToolSpec {
                name: "read".into(),
                parameters: "{}".into(),
                ..crate::ToolSpec::default()
            }],
            ..GenerationOptions::default()
        };
        let mut hold = crate::tools::CallHold::new(&options);
        let mut shown = String::new();
        for piece in [
            "Reading.",
            "\n<tool",
            "_call>{\"name\":\"read\",\"arguments\":{}}</tool_call>",
        ] {
            hold.show(piece, &mut |t| shown.push_str(t));
        }
        let mut result = GenerationResult {
            text: "Reading.\n<tool_call>{\"name\":\"read\",\"arguments\":{}}</tool_call>".into(),
            tokens: Vec::new(),
            finish_reason: FinishReason::Stop,
            prompt_tokens: 0,
            completion_tokens: 0,
            time_to_first_token_ms: 0.0,
            decode_tokens_per_second: 0.0,
            thinking_chars: 0,
            thinking: String::new(),
            tool_calls: Vec::new(),
            server_reason: None,
        };
        hold.finish(&mut |t| shown.push_str(t), &mut result);
        assert_eq!(shown, "Reading.\n");
        assert_eq!(
            (result.text.as_str(), result.finish_reason),
            ("Reading.", FinishReason::ToolCalls)
        );
        assert_eq!(result.tool_calls[0].name, "read");
    }

    #[test]
    fn a_build_without_llguidance_reports_the_schema_as_unsupported() {
        let refused = generator_error(format!(
            "generator: {NO_GUIDANCE} (guidance_type=\"json_schema\"). Rebuild with use_guidance=true."
        ));
        assert!(
            matches!(refused, TextError::JsonSchemaUnsupported(_)),
            "{refused}"
        );
        assert!(matches!(
            generator_error("generator: out of memory".into()),
            TextError::GenerationFailed(_)
        ));
    }

    #[test]
    fn hidden_states_pool_to_the_unit_length_mean_of_their_tokens() {
        let vector =
            pool_hidden_states(&[1.0, 0.0, 5.0, 8.0], &[1, 2, 2], 2).expect("a valid tensor");
        assert_eq!(vector, [0.6, 0.8]);
    }

    #[test]
    fn hidden_states_of_any_other_shape_are_refused() {
        for (data, shape, tokens) in [
            (vec![1.0; 4], vec![2, 2], 2),
            (vec![1.0; 4], vec![2, 1, 2], 1),
            (vec![1.0; 4], vec![1, 2, 2], 3),
            (vec![1.0; 3], vec![1, 2, 2], 2),
            (vec![], vec![1, 0, 2], 0),
            (vec![1.0; 2], vec![1, -1, -2], 1),
        ] {
            let refused = pool_hidden_states(&data, &shape, tokens).unwrap_err();
            assert!(
                matches!(refused, TextError::GenerationFailed(_)),
                "{shape:?}"
            );
        }
        assert!(pool_hidden_states(&[0.0; 2], &[1, 1, 2], 1).is_err());
    }

    #[test]
    fn a_model_without_the_output_is_told_how_to_export_one() {
        let refused = hidden_states_error(
            "hidden states: Generator output 'hidden_states' was not found.".into(),
        );
        assert!(
            matches!(&refused, TextError::EmbeddingsUnsupported(d) if d.contains("include_hidden_states=true")),
            "{refused}"
        );
        assert!(matches!(
            hidden_states_error("hidden states: out of memory".into()),
            TextError::GenerationFailed(_)
        ));
    }

    #[test]
    fn providers_name_genai_s_identifiers() {
        assert_eq!(Provider::Cpu.name(), None);
        assert_eq!(Provider::Cuda.name(), Some(c"cuda"));
        assert_eq!(Provider::DirectMl.name(), Some(c"dml"));
        assert_eq!(Provider::MigraphX.name(), Some(c"MIGraphX"));
        assert_eq!(Provider::MigraphX.plugin(), Some("MIGraphX"));
        assert_eq!(Provider::MigraphX.options(), [(c"device_id", c"0")]);
        assert_eq!(Provider::Cuda.plugin(), Some("CUDAExecutionProvider"));
        assert!(Provider::Cuda.options().is_empty());
        for provider in [Provider::Cpu, Provider::DirectMl] {
            assert_eq!(provider.plugin(), None, "{provider:?}");
            assert!(provider.options().is_empty(), "{provider:?}");
        }
    }

    #[test]
    fn a_plugin_provider_is_registered_first_and_a_missing_module_refuses_it() {
        fn missing(name: &str) -> Result<(), String> {
            Err(format!("{name} has no module"))
        }
        fn registers(name: &str) -> Result<(), String> {
            assert!(["MIGraphX", "CUDAExecutionProvider"].contains(&name));
            Ok(())
        }
        for provider in [Provider::MigraphX, Provider::Cuda] {
            let refused = register_plugin(provider, Some(missing)).unwrap_err();
            assert!(
                matches!(&refused, TextError::ProviderUnavailable(d) if d.contains("has no module")),
                "{refused}"
            );
            register_plugin(provider, Some(registers)).unwrap();
        }
        for provider in [Provider::Cpu, Provider::DirectMl] {
            register_plugin(provider, Some(missing)).unwrap();
        }
    }

    #[test]
    fn a_provider_name_is_parsed_once_and_an_unknown_one_is_refused() {
        for (name, provider) in [
            ("", Provider::Cpu),
            ("cpu", Provider::Cpu),
            ("cuda", Provider::Cuda),
            ("dml", Provider::DirectMl),
            ("migraphx", Provider::MigraphX),
        ] {
            assert_eq!(name.parse::<Provider>().unwrap(), provider, "{name}");
        }
        // Taken for the CPU before, in ObservANT's ask: a typo ran a CUDA request on the CPU.
        for name in ["gpu", "CUDA", "directml", "MIGraphX", "rocm"] {
            let err = name.parse::<Provider>().unwrap_err();
            assert!(
                matches!(err, TextError::ProviderUnavailable(_)),
                "{name}: {err}"
            );
        }
    }
}
