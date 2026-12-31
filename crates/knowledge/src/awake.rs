//! A computer that reads for hours must not fall asleep over it.

/// No sleep while the calling thread lives, or until it calls this with `false`; the screen may still go dark. Only on
/// Windows: on Linux the desktop's own setting decides.
#[cfg(windows)]
pub fn stay_awake(awake: bool) {
    use windows_sys::Win32::System::Power::{
        SetThreadExecutionState, ES_CONTINUOUS, ES_SYSTEM_REQUIRED,
    };
    let wanted = if awake { ES_SYSTEM_REQUIRED } else { 0 };
    // SAFETY: takes flags only and touches no memory of ours.
    unsafe { SetThreadExecutionState(ES_CONTINUOUS | wanted) };
}

#[cfg(not(windows))]
pub fn stay_awake(_: bool) {}
