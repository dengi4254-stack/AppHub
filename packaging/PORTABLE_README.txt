App Hub — портативная сборка x64 (прототип, черновик 0.9.0-draft)

Требования: Windows 10 22H2 x64 (сборка 19045) или Windows 11 x64, Microsoft Edge WebView2 Runtime
(в Windows 11 входит в состав; в Windows 10 может потребоваться официальный Evergreen WebView2 Runtime).

Запуск: AppHub.exe. Не удаляйте папку catalog рядом с ним. Если рядом есть WebView2Loader.dll
(локальная GNU-сборка), не удаляйте и его; в MSVC-сборке загрузчик WebView2 статически встроен в exe.
Портативная сборка не устанавливает службы, драйверы и ярлыки, не пишет в реестр и не требует прав
администратора. Данные (SQLite, загрузки, установленные Portable-приложения) хранятся в
%LOCALAPPDATA%\local.apphub.desktop; переопределения: APP_HUB_DB_PATH, APP_HUB_DOWNLOAD_DIR, APP_HUB_APPS_DIR.

Сборка не подписана Authenticode (ожидается предупреждение SmartScreen). В индексе пакетов
catalog/packages.json 117 записей: две проверенные вручную (zoxide 0.11.0 и FilesMate Polish454,
Portable ZIP) и 115 тестовых пакетов из официальных GitHub Releases (Portable ZIP, Portable EXE,
EXE-установщики, MSI; SHA-256 из digest GitHub, ручная установка не проверялась). Проверка
обновлений App Hub работает в режиме «только уведомление» по подписанному манифесту в GitHub
Releases; автоматической загрузки и установки нет.
Подробности — в release-notes.md и README.md.
