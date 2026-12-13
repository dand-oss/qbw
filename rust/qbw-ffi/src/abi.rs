//! The exported functions.
//!
//! Every function returns a status: [`QBW_OK`], [`QBW_ERROR`] with a message,
//! or [`QBW_PANIC`] when the reader panicked, which is caught here and never
//! crosses into the caller. Text going in is UTF-8 with a length; text coming
//! out is a [`QbwBuffer`] that the caller hands back to [`qbw_buffer_free`].

use std::any::Any;
use std::ffi::c_void;
use std::panic::{self, AssertUnwindSafe};
use std::{ptr, slice, str};

use crate::datasets;

/// The call succeeded.
pub const QBW_OK: i32 = 0;
/// The call failed; the error buffer holds why.
pub const QBW_ERROR: i32 = 1;
/// The reader panicked; the error buffer holds the panic message.
pub const QBW_PANIC: i32 = 2;

/// UTF-8 bytes owned by this library until [`qbw_buffer_free`] takes them back.
#[repr(C)]
pub struct QbwBuffer {
    /// The first byte, or null for an empty buffer.
    pub ptr: *mut u8,
    /// The number of bytes.
    pub len: usize,
}

impl QbwBuffer {
    fn of(text: String) -> Self {
        let boxed = text.into_bytes().into_boxed_slice();
        let len = boxed.len();
        let ptr = Box::into_raw(boxed).cast::<u8>();
        Self { ptr, len }
    }
}

/// Opens the company file at `path` (`path_len` UTF-8 bytes) and stores its
/// handle in `company`.
///
/// # Safety
///
/// `path` must point to `path_len` readable bytes, and `company` and `error`
/// must be valid for writes.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qbw_open(
    path: *const u8,
    path_len: usize,
    company: *mut *mut c_void,
    error: *mut QbwBuffer,
) -> i32 {
    // SAFETY: the caller promises `path` holds `path_len` readable bytes.
    let bytes = unsafe { bytes_of(path, path_len) };
    let outcome = guarded(|| {
        let path = str::from_utf8(bytes).map_err(|err| format!("the path is not UTF-8: {err}"))?;
        datasets::open(path)
    });
    match outcome {
        Ok(opened) => {
            // SAFETY: the caller promises `company` is valid for a write.
            unsafe { company.write(Box::into_raw(Box::new(opened)).cast::<c_void>()) };
            QBW_OK
        }
        // SAFETY: the caller promises `error` is valid for a write.
        Err(failure) => unsafe { failure.report(error) },
    }
}

/// Writes the dataset named `name` (`name_len` UTF-8 bytes) of `company` as
/// JSON into `json`.
///
/// # Safety
///
/// `company` must come from [`qbw_open`] and not be closed yet, `name` must
/// point to `name_len` readable bytes, and `json` and `error` must be valid
/// for writes.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qbw_dataset(
    company: *const c_void,
    name: *const u8,
    name_len: usize,
    json: *mut QbwBuffer,
    error: *mut QbwBuffer,
) -> i32 {
    // SAFETY: the caller promises `name` holds `name_len` readable bytes.
    let bytes = unsafe { bytes_of(name, name_len) };
    // SAFETY: the caller promises `company` is a live handle from `qbw_open`.
    let opened = unsafe { company.cast::<datasets::Opened>().as_ref() };
    let outcome = guarded(|| {
        let opened = opened.ok_or_else(|| "the company handle is null".to_owned())?;
        let name =
            str::from_utf8(bytes).map_err(|err| format!("the dataset name is not UTF-8: {err}"))?;
        datasets::json(opened, name)
    });
    match outcome {
        Ok(text) => {
            // SAFETY: the caller promises `json` is valid for a write.
            unsafe { json.write(QbwBuffer::of(text)) };
            QBW_OK
        }
        // SAFETY: the caller promises `error` is valid for a write.
        Err(failure) => unsafe { failure.report(error) },
    }
}

/// Takes back a buffer that this library handed out.
///
/// # Safety
///
/// `buffer` must come from this library and not have been freed before.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qbw_buffer_free(buffer: QbwBuffer) {
    if !buffer.ptr.is_null() {
        let raw = ptr::slice_from_raw_parts_mut(buffer.ptr, buffer.len);
        // SAFETY: the buffer was made by `QbwBuffer::of` from a boxed slice of
        // exactly this pointer and length, and is freed only once.
        drop(unsafe { Box::from_raw(raw) });
    }
}

/// Closes a company opened by [`qbw_open`].
///
/// # Safety
///
/// `company` must come from [`qbw_open`] and not have been closed before.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qbw_close(company: *mut c_void) {
    if !company.is_null() {
        // SAFETY: the handle was made by `Box::into_raw` in `qbw_open` and is
        // closed only once.
        drop(unsafe { Box::from_raw(company.cast::<datasets::Opened>()) });
    }
}

/// Why a call failed.
enum Failure {
    Error(String),
    Panic(String),
}

impl Failure {
    /// Writes the message into `error` and returns the status for it.
    ///
    /// # Safety
    ///
    /// `error` must be valid for a write.
    unsafe fn report(self, error: *mut QbwBuffer) -> i32 {
        let (status, message) = match self {
            Self::Error(message) => (QBW_ERROR, message),
            Self::Panic(message) => (QBW_PANIC, message),
        };
        if !error.is_null() {
            // SAFETY: the caller promises `error` is valid for a write.
            unsafe { error.write(QbwBuffer::of(message)) };
        }
        status
    }
}

/// Runs `work`, turning a panic into a [`Failure::Panic`].
fn guarded<T>(work: impl FnOnce() -> Result<T, String>) -> Result<T, Failure> {
    match panic::catch_unwind(AssertUnwindSafe(work)) {
        Ok(Ok(value)) => Ok(value),
        Ok(Err(message)) => Err(Failure::Error(message)),
        Err(payload) => Err(Failure::Panic(panic_message(payload.as_ref()))),
    }
}

fn panic_message(payload: &(dyn Any + Send)) -> String {
    payload
        .downcast_ref::<&str>()
        .map(|text| (*text).to_owned())
        .or_else(|| payload.downcast_ref::<String>().cloned())
        .unwrap_or_else(|| "the reader panicked".to_owned())
}

/// The bytes at `start`, or none when it is null.
///
/// # Safety
///
/// A non-null `start` must point to `len` readable bytes that outlive the call.
unsafe fn bytes_of<'call>(start: *const u8, len: usize) -> &'call [u8] {
    if start.is_null() {
        &[]
    } else {
        // SAFETY: the caller promises `start` holds `len` readable bytes.
        unsafe { slice::from_raw_parts(start, len) }
    }
}
