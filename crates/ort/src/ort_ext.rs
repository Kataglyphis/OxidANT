//! Shared helpers for working with `ort` (ONNX Runtime) results and outputs.
//! `ort::Error<SessionBuilder>` is not `Send + Sync`, so anyhow's `.context()` cannot take it.

use std::ffi::{c_char, c_int, CString};
use std::fmt::Debug;
use std::ptr::NonNull;

use anyhow::{bail, Context, Result};
use ort::ep::ArbitrarilyConfigurableExecutionProvider;
use ort::session::{RunOptions, Session};
use ort::value::{DynValue, PrimitiveTensorElementType, TensorRef};
use ort::AsPointer;

/// Maps `ort::Error<R>` for any `R` into `anyhow::Error` through its unconditional `Display`.
pub trait OrtResultExt<T> {
    fn with_ort_context(self, msg: &'static str) -> Result<T>;
}

impl<T, R> OrtResultExt<T> for std::result::Result<T, ort::Error<R>> {
    #[inline]
    fn with_ort_context(self, msg: &'static str) -> Result<T> {
        self.map_err(|e| anyhow::anyhow!("{msg}: {e}"))
    }
}

/// Extract the first output of an ORT run as owned `(shape, flat_f32_data)`; bails on dynamic dims.
pub fn extract_first_f32_output(
    outputs: &ort::session::SessionOutputs<'_>,
) -> Result<(Vec<usize>, Vec<f32>)> {
    let (_, out) = outputs.iter().next().context("Model returned no outputs")?;

    let (shape, data) = out
        .try_extract_tensor::<f32>()
        .context("Failed to extract f32 tensor from ORT output")?;

    let mut dims = Vec::with_capacity(shape.len());
    for &d in shape.iter() {
        if d < 0 {
            bail!("ORT output had dynamic/negative dimension: {d}");
        }
        dims.push(d as usize);
    }

    Ok((dims, data.to_vec()))
}

/// An execution provider behind a pointer; `ort` 2.0.0-rc.15's own trait has a const name and a static check, so no `dyn`.
pub trait Provider: Send + Sync {
    /// ONNX Runtime's name, e.g. `CUDAExecutionProvider`.
    fn name(&self) -> &'static str;
    /// Whether the loaded ONNX Runtime was built with it; a plugin answers whether its module is on disk.
    fn is_available(&self) -> ort::Result<bool>;
    /// Appends it to `builder`'s session options.
    fn register(&self, builder: &mut ort::session::builder::SessionBuilder) -> ort::Result<()>;
    /// [`Self::register`] for a session of `model`; a provider that compiles it may keep the result.
    fn register_for(
        &self,
        builder: &mut ort::session::builder::SessionBuilder,
        _model: &std::path::Path,
    ) -> ort::Result<()> {
        self.register(builder)
    }
    /// The file for `model` as this provider compiled it, written there or not; `None` when it keeps none as an ONNX model.
    fn compiled_model(&self, _model: &std::path::Path) -> Option<std::path::PathBuf> {
        None
    }
}

/// One of `ort`'s built-in providers as a [`Provider`].
pub struct Builtin<E>(pub E);

impl<E: ort::ep::ExecutionProvider> Provider for Builtin<E> {
    fn name(&self) -> &'static str {
        E::NAME
    }

    fn is_available(&self) -> ort::Result<bool> {
        E::is_available()
    }

    fn register(&self, builder: &mut ort::session::builder::SessionBuilder) -> ort::Result<()> {
        self.0.register(builder)
    }
}

/// The thread counts oneDNN is pointed at: ONNX Runtime reads the count only while it creates the session.
static DNNL_THREADS: [c_int; 257] = {
    let mut counts = [0; 257];
    let mut n = 0;
    while n < counts.len() {
        counts[n] = n as c_int;
        n += 1;
    }
    counts
};

/// oneDNN on a pool of its own, which ignores ONNX Runtime's thread count unless it is told one.
#[derive(Debug, Clone)]
pub struct Dnnl(ort::ep::OneDNN);

impl Dnnl {
    /// `threads` of them, 256 at most; 0 takes one per physical core.
    pub fn with_threads(threads: usize) -> Self {
        let count = &DNNL_THREADS[threads.min(DNNL_THREADS.len() - 1)];
        let address = std::ptr::from_ref(count).expose_provenance();
        Self(ort::ep::OneDNN::default().with_arbitrary_config("threadpool_args", address))
    }
}

impl Provider for Dnnl {
    fn name(&self) -> &'static str {
        <ort::ep::OneDNN as ort::ep::ExecutionProvider>::NAME
    }

    fn is_available(&self) -> ort::Result<bool> {
        <ort::ep::OneDNN as ort::ep::ExecutionProvider>::is_available()
    }

    fn register(&self, builder: &mut ort::session::builder::SessionBuilder) -> ort::Result<()> {
        ort::ep::ExecutionProvider::register(&self.0, builder)
    }
}

/// Every output of one run, without `Session::run`'s exclusive borrow: ONNX Runtime documents `Run` as safe from several
/// threads, and the C++ engine ran it so on every provider but DirectML, for which the caller holds a lock. `gives_back`
/// frees what the session keeps of its memory on the processor for the next run.
pub(crate) fn run_shared<T: PrimitiveTensorElementType + Debug>(
    session: &Session,
    inputs: &[(&str, TensorRef<'_, T>)],
    gives_back: bool,
) -> ort::Result<Vec<DynValue>> {
    let c_names = |names: Vec<&str>| -> ort::Result<Vec<CString>> {
        names
            .into_iter()
            .map(|name| CString::new(name).map_err(|err| ort::Error::new(err.to_string())))
            .collect()
    };
    let input_names = c_names(inputs.iter().map(|(name, _)| *name).collect())?;
    let output_names = c_names(session.outputs().iter().map(|o| o.name()).collect())?;
    let pointers = |names: &[CString]| -> Vec<*const c_char> {
        names.iter().map(|name| name.as_ptr()).collect()
    };
    let (input_pointers, output_pointers) = (pointers(&input_names), pointers(&output_names));
    let tensors: Vec<_> = inputs.iter().map(|(_, tensor)| tensor.ptr()).collect();
    let mut outputs = vec![std::ptr::null_mut(); output_names.len()];
    let mut options = RunOptions::new()?;
    if gives_back {
        options.set("memory.enable_memory_arena_shrinkage", "cpu:0")?;
    }
    // SAFETY: the session, the options, the names and the tensors outlive the call, and each array is as long as the count beside it.
    let status = unsafe {
        (ort::api().Run)(
            session.ptr().cast_mut(),
            options.ptr(),
            input_pointers.as_ptr(),
            tensors.as_ptr(),
            tensors.len(),
            output_pointers.as_ptr(),
            output_pointers.len(),
            outputs.as_mut_ptr(),
        )
    };
    // SAFETY: the status comes from the call above and is consumed once.
    unsafe { ort::Error::result_from_status(status) }?;
    outputs
        .into_iter()
        .map(|output| {
            let output = NonNull::new(output)
                .ok_or_else(|| ort::Error::new("ONNX Runtime returned a null output"))?;
            // SAFETY: a successful run hands over each output once, made with the session's allocator.
            Ok(unsafe { DynValue::from_ptr(output, Some(session.allocator())) })
        })
        .collect()
}
