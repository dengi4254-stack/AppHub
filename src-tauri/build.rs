fn main() {
    // На GNU-тулчейне (MinGW) tauri-build передаёт путь к иконке .ico компилятору
    // ресурсов windres. windres не открывает файлы, если в пути есть не-ASCII
    // символы (например, кириллица в имени профиля Windows). Поэтому для
    // target_env = "gnu" копируем иконку в ASCII-каталог OUT_DIR и указываем
    // tauri-build этот путь. На MSVC-тулчейне используется штатный путь.
    let mut windows = tauri_build::WindowsAttributes::new();

    if cfg!(target_env = "gnu") {
        if let Ok(out_dir) = std::env::var("OUT_DIR") {
            if out_dir.is_ascii() {
                let manifest_dir = std::path::PathBuf::from(
                    std::env::var("CARGO_MANIFEST_DIR").expect("CARGO_MANIFEST_DIR не задан"),
                );
                let icon = manifest_dir.join("icons").join("icon.ico");
                let ascii_icon = std::path::PathBuf::from(&out_dir).join("app-icon.ico");
                if let Err(error) = std::fs::copy(&icon, &ascii_icon) {
                    println!(
                        "cargo:warning=не удалось скопировать {} в {}: {error}",
                        icon.display(),
                        ascii_icon.display()
                    );
                } else {
                    windows = windows.window_icon_path(ascii_icon);
                }
            }
        }
    }

    let attributes = tauri_build::Attributes::new().windows_attributes(windows);
    if let Err(error) = tauri_build::try_build(attributes) {
        panic!("tauri-build завершился с ошибкой: {error:#}");
    }
}
