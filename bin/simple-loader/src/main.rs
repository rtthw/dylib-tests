
use common::*;

fn main() -> Result<()> {
    let lib_path = target_dir_path().join("debug").join("libsimple.so");
    let library = unsafe { libloading::Library::new(&lib_path)? };

    let get_data = unsafe {
        library.get::<extern "C" fn() -> Data>(b"get_data")?
    };

    println!("DATA: {:?}", get_data());

    Ok(())
}
