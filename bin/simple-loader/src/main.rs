
use std::path::PathBuf;

use ffi::*;

fn main() -> Result<(), String> {
    println!("ffi::something() = {}", ffi::something());
    let lib_path = PathBuf::from(TARGET_DIR).join("debug").join("libsimple.so");
    let library = unsafe {
        libloading::Library::new(&lib_path)
            .map_err(|e| String::from(e.to_string()))?
    };

    {
        let make_ascii_lowercase = unsafe {
            library.get::<extern "C" fn(&mut ffi::String)>(b"make_ascii_lowercase")
                .map_err(|e| String::from(e.to_string()))?
        };
        let do_something_weird = unsafe {
            library.get::<extern "C" fn(&ffi::String) -> ffi::String>(b"do_something_weird")
                .map_err(|e| String::from(e.to_string()))?
        };
        let mut value = do_something_weird(&"ABc4E f G h".to_string().into());
        println!("do_something_weird(\"ABc4E f G h\") = {}", value);
        let value_before = value.to_string();
        make_ascii_lowercase(&mut value);
        println!("make_ascii_lowercase(\"{}\") = {}", value_before, value);
    }

    Ok(())
}
