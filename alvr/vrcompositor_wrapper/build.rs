#[cfg(target_os = "linux")]
fn main() {
    use xshell::{Shell, cmd};

    let target_dir = alvr_filesystem::target_dir();

    let sh = Shell::new().unwrap();
    let command = format!(
        "g++ -shared -fPIC $(pkg-config --cflags libdrm) drm-lease-shim.cpp -o {}/alvr_drm_lease_shim.so",
        target_dir.display()
    );
    cmd!(sh, "bash -c {command}").run().unwrap();
}

#[cfg(not(target_os = "linux"))]
fn main() {}
