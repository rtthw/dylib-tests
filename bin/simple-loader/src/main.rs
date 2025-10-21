
use std::path::PathBuf;

use ffi::*;

fn main() -> Result<(), String> {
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
        let mut value = "ABc4E".to_string().into();
        make_ascii_lowercase(&mut value);
        println!("make_ascii_lowercase(\"ABc4E\") = {}", value);
    }

    Ok(())
}
