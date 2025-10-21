#![no_std]

use ffi::*;

#[unsafe(no_mangle)]
pub extern "C" fn make_ascii_lowercase(s: &mut String) {
    s.make_ascii_lowercase();
}

#[unsafe(no_mangle)]
pub extern "C" fn do_something_weird(s: &String) -> String {
    let to_upper = move |s: &String| {
        core::hint::black_box(s);
        let iter = s.split(' ');
        if iter.clone().count() > 3 {
            s.split(' ').nth(1).unwrap().to_uppercase().into()
        } else {
            s.repeat(2).to_ascii_uppercase().into()
        }
    };
    let mut output = to_upper(&s.repeat(2).into());
    make_ascii_lowercase(&mut output);
    to_upper(&output)
}
