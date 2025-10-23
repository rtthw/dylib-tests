// #![no_std]

#[cfg(feature = "alloc")]
extern crate alloc;

mod ffi_ptr;
mod ffi_string;
mod ffi_vec;

pub use ffi_ptr::*;
pub use ffi_string::*;
pub use ffi_vec::*;

pub const WORKSPACE_DIR: &'static str = env!("WORKSPACE_DIR");
pub const TARGET_DIR: &'static str = env!("TARGET_DIR");

#[link(name = "thing")]
unsafe extern "C" {
    #[link_name = "something"]
    fn _something() -> *const std::ffi::c_char;
}

pub fn something() -> &'static str {
    unsafe { std::ffi::CStr::from_ptr(_something()) }.to_str().unwrap()
}
