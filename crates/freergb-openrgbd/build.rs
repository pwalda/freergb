// Version information in freergb-openrgbd.exe's properties, as in freergb-sensord. Only a
// Windows host has the resource compiler, so a cross-lint skips it.
fn main() {
    if cfg!(windows) && std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("windows") {
        tauri_winres::WindowsResource::new()
            .set("ProductName", "freeRGB")
            .set("FileDescription", "OpenRGB service for freeRGB")
            .set("OriginalFilename", "freergb-openrgbd.exe")
            .set("LegalCopyright", "GPL-2.0-or-later")
            .compile()
            .expect("compile the Windows version resource");
    }
}
