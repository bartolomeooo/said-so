use std::process::Command;

fn main() {
    println!("cargo:rerun-if-changed=build.rs");
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("macos") {
        link_clang_runtime();
    }
    #[cfg(windows)]
    add_windows_icon();
}

#[cfg(windows)]
fn add_windows_icon() {
    println!("cargo:rerun-if-changed=assets/icon.ico");
    let mut resource = winresource::WindowsResource::new();
    resource.set_icon("assets/icon.ico").set("ProductName", "Said So");
    resource.set("FileDescription", "Said So");
    if let Err(error) = resource.compile() {
        println!("cargo:warning=The program has no icon: {error}");
    }
}

fn link_clang_runtime() {
    let Ok(output) = Command::new("clang").arg("--print-runtime-dir").output() else { return };
    let folder = String::from_utf8_lossy(&output.stdout);
    println!("cargo:rustc-link-search=native={}", folder.trim());
    println!("cargo:rustc-link-lib=static=clang_rt.osx");
}
