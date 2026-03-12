use std::env;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};

fn copy_non_rs_files(src_root: &Path, dst_root: &Path) -> io::Result<()> {
    if !src_root.exists() {
        return Ok(());
    }

    for entry in fs::read_dir(src_root)? {
        let entry = entry?;
        let src_path = entry.path();
        let relative = src_path.strip_prefix(src_root).unwrap_or(&src_path);
        let dst_path = dst_root.join(relative);

        if src_path.is_dir() {
            fs::create_dir_all(&dst_path)?;
            copy_non_rs_files(&src_path, &dst_path)?;
        } else {
            let is_rust_source = src_path
                .extension()
                .and_then(|ext| ext.to_str())
                .map(|ext| ext.eq_ignore_ascii_case("rs"))
                .unwrap_or(false);

            if !is_rust_source {
                if let Some(parent) = dst_path.parent() {
                    fs::create_dir_all(parent)?;
                }
                fs::copy(&src_path, &dst_path)?;
            }
        }
    }

    Ok(())
}

fn main() {
    println!("cargo:rerun-if-changed=src");

    let manifest_dir = PathBuf::from(env::var("CARGO_MANIFEST_DIR").expect("CARGO_MANIFEST_DIR is not set"));
    let out_dir = PathBuf::from(env::var("OUT_DIR").expect("OUT_DIR is not set"));

    // OUT_DIR: target/<profile>/build/<pkg>/out -> target/<profile>
    let profile_dir = out_dir
        .ancestors()
        .nth(3)
        .expect("failed to resolve target profile directory from OUT_DIR");

    let src_root = manifest_dir.join("src");
    let dst_root = profile_dir.join("src");

    if let Err(error) = copy_non_rs_files(&src_root, &dst_root) {
        panic!(
            "Failed to copy non-Rust files from '{}' to '{}': {error}",
            src_root.display(),
            dst_root.display()
        );
    }
}
