#![no_std]

use ffi::*;

#[unsafe(no_mangle)]
pub extern "C" fn make_ascii_lowercase(s: &mut String) {
    s.make_ascii_lowercase();
}
