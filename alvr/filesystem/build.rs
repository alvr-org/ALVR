use std::{env, path::PathBuf, process::Command};

fn main() {
    let cargo_path = PathBuf::from(env::var("CARGO").unwrap());
    let manifest_path = PathBuf::from(env::var("CARGO_MANIFEST_DIR").unwrap()).join("Cargo.toml");

    let output = Command::new(cargo_path)
        .args([
            "metadata",
            "--format-version",
            "1",
            "--no-deps",
            "--manifest-path",
        ])
        .arg(manifest_path)
        .output()
        .unwrap();

    let metadata = serde_json::from_slice::<serde_json::Value>(&output.stdout).unwrap();
    let target_dir = metadata["target_directory"].as_str().unwrap();

    println!("cargo::rustc-env=ALVR_TARGET_DIR={target_dir}");
}
