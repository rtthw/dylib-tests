
use common::*;

#[unsafe(no_mangle)]
pub extern "C" fn get_data() -> Data {
    Data {
        name: "simple",
        text: "It's simple, really".to_string(),
    }
}
