use std::ffi::c_char;




#[unsafe(no_mangle)]
pub extern "C" fn something() -> *const c_char {
    c"something".as_ptr()
}
