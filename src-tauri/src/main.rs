// Обычное GUI-приложение Windows: в release-сборке не показываем окно консоли.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

fn main() {
    app_hub_lib::run()
}
