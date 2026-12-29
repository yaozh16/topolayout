//! C ABI v1: length-delimited UTF-8 with library-owned return storage.
use std::{panic::catch_unwind, ptr, slice};

#[repr(C)]
#[derive(Default)]
pub struct Buffer {
    pub data: *const u8,
    pub len: usize,
}

#[unsafe(no_mangle)]
pub extern "C" fn topolayout_abi_version() -> u32 {
    1
}

/// # Safety
/// Supply a contiguous readable byte array of length len and an exclusive,
/// initialized, empty Buffer. Input and output storage must not alias.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn topolayout_compute(input: *const u8, len: usize, out: *mut Buffer) -> u32 {
    if input.is_null() || out.is_null() || len > isize::MAX as usize {
        return 1;
    }
    // SAFETY: out is exclusive and initialized by the caller.
    let out = unsafe { &mut *out };
    if !out.data.is_null() || out.len != 0 {
        return 1;
    }
    // SAFETY: the caller holds the input alive for the entire synchronous call.
    let bytes = unsafe { slice::from_raw_parts(input, len) };
    match catch_unwind(|| {
        let (status, result) = match topolayout::json::compute(bytes) {
            Ok(data) => (0, data),
            Err(message) => (2, message.into_bytes()),
        };
        (status, result.into_boxed_slice())
    }) {
        Ok((status, boxed)) => {
            out.len = boxed.len();
            out.data = Box::into_raw(boxed).cast();
            status
        }
        Err(_) => 3,
    }
}

/// # Safety
/// The argument must be null, empty, or the unique unchanged result of
/// topolayout_compute from this same instance. No readers may remain.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn topolayout_free(out: *mut Buffer) {
    if out.is_null() {
        return;
    }
    // SAFETY: the caller grants exclusive access. Reset before releasing.
    let result = std::mem::take(unsafe { &mut *out });
    if !result.data.is_null() {
        let raw = ptr::slice_from_raw_parts_mut(result.data.cast_mut(), result.len);
        // SAFETY: compute allocated this exact slice with Box::into_raw.
        drop(unsafe { Box::from_raw(raw) });
    }
}
