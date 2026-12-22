//! Embeds the interface, the icon and the window permissions.
/// Runs the standard Tauri preparation.
fn main() {
    println!("cargo:rerun-if-changed=../ui");
    tauri_build::build()
}
