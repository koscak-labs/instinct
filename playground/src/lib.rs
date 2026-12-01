//! Browser playground: the real instinct engine (src/main.rs, unchanged on native builds)
//! compiled to wasm32-unknown-unknown, with raw `extern "C"` exports and manual memory.
//! No wasm-bindgen, no third-party crates.
//!
//! Protocol: JS calls `alloc(n)`, writes a UTF-8 JSON request there, calls `call(ptr, n)`,
//! reads the reply from `out_ptr()` / `out_len()`, then `release(ptr, n)` for the request.

#[path = "../../src/main.rs"]
#[allow(dead_code, unused_imports)]
mod engine;

use std::cell::RefCell;

thread_local! { static OUT: RefCell<Vec<u8>> = const { RefCell::new(Vec::new()) }; }

#[no_mangle]
pub extern "C" fn alloc(n: usize) -> *mut u8 {
    let mut v = Vec::<u8>::with_capacity(n.max(1));
    let p = v.as_mut_ptr();
    std::mem::forget(v);
    p
}

#[no_mangle]
pub unsafe extern "C" fn release(p: *mut u8, n: usize) {
    drop(Vec::from_raw_parts(p, 0, n.max(1)));
}

/// Runs one request. Returns the reply length; the bytes are at `out_ptr()`.
#[no_mangle]
pub unsafe extern "C" fn call(p: *const u8, n: usize) -> usize {
    let req = String::from_utf8_lossy(std::slice::from_raw_parts(p, n)).into_owned();
    let reply = engine::playground_api::handle(&req).into_bytes();
    OUT.with(|o| {
        *o.borrow_mut() = reply;
        o.borrow().len()
    })
}

#[no_mangle]
pub extern "C" fn out_ptr() -> *const u8 {
    OUT.with(|o| o.borrow().as_ptr())
}
