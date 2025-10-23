use std::path::PathBuf;

fn main() {
    let workspace_dir = PathBuf::from(std::env::var("CARGO_MANIFEST_DIR").unwrap())
        .parent().unwrap()
        .parent().unwrap()
        .to_path_buf();
    let target_dir = workspace_dir.join("target");
    println!("cargo:rustc-env=WORKSPACE_DIR={}", workspace_dir.display());
    println!("cargo:rustc-env=TARGET_DIR={}", target_dir.display());
    println!("cargo:rustc-link-search={}", target_dir.join("debug").display());
}
