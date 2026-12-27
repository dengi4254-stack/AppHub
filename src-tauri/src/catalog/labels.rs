//! Русские подписи значений каталога для поискового индекса (`search_text`).
//!
//! Должны совпадать с подписями в `src/lib/catalog.ts`: поиск по словам
//! «репозиторий», «файлы и проводники», «проверено редакцией 2» и т. п.
//! должен находить записи так же, как в браузерном предпросмотре.

pub const RECORD_TYPE_LABELS: &[(&str, &str)] = &[
    ("application", "Приложение"),
    ("ecosystem_tool", "Инструмент экосистемы"),
    ("candidate_name", "Имя-кандидат"),
];

pub const VERIFICATION_LABELS: &[(&str, &str)] = &[
    ("catalog_checked_edition_2", "Проверено редакцией 2"),
    ("catalog_only", "Только каталог"),
    ("ecosystem_reference", "Экосистема"),
    ("name_only", "Только имя"),
];

pub const LINK_STATUS_LABELS: &[(&str, &str)] = &[
    ("repository", "Репозиторий"),
    ("homepage", "Официальный сайт"),
    ("search_url", "Только поиск GitHub"),
    ("generic_github_url", "Общая ссылка GitHub"),
    ("catalog_aggregator_url", "Ссылка на агрегатор"),
    ("missing_url", "Ссылка не найдена"),
];

pub const CATEGORY_LABELS: &[(&str, &str)] = &[
    ("ai_tools", "ИИ-инструменты"),
    ("development", "Разработка"),
    ("graphics_media", "Графика и медиа"),
    ("files", "Файлы и проводники"),
    ("documents", "Документы"),
    (
        "communications_data_finance_games",
        "Связь, данные, финансы, игры",
    ),
    ("terminals", "Терминалы"),
    ("network", "Сеть"),
    ("monitoring", "Мониторинг и диагностика"),
    ("desktop_shell", "Рабочий стол и оболочка"),
    ("devices_remote", "Устройства и удалённый доступ"),
    ("productivity_finance", "Продуктивность и финансы"),
    ("data", "Данные"),
    ("security", "Безопасность"),
    ("downloads", "Загрузки"),
    ("communications", "Коммуникации"),
    ("backup", "Резервное копирование"),
    ("browsers", "Браузеры"),
];

pub const REVIEW_FLAG_LABELS: &[(&str, &str)] = &[
    (
        "review_possible_shell_or_desktop_change",
        "Возможно изменение оболочки или рабочего стола",
    ),
    (
        "review_possible_admin_or_service",
        "Возможны права администратора или служба",
    ),
    (
        "review_possible_external_paid",
        "Возможны платные внешние сервисы",
    ),
];

pub const AUDIT_FLAG_LABELS: &[(&str, &str)] = &[
    ("mentioned_win10_list", "Упомянут в списке для Windows 10"),
    ("mentioned_win11_list", "Упомянут в списке для Windows 11"),
    ("duplicate_occurrences", "Несколько вхождений в каталоге"),
    ("also_in_section_5_names", "Также в списке имён раздела 5"),
    (
        "appears_in_multiple_section5_groups",
        "В нескольких группах раздела 5",
    ),
    (
        "catalog_aggregator_url_not_upstream",
        "Ссылка ведёт на агрегатор, не на upstream",
    ),
    (
        "generic_github_url",
        "Общая ссылка GitHub без конкретного репозитория",
    ),
    ("malformed_md_link", "Повреждённая Markdown-ссылка в исходнике"),
    ("missing_url", "Ссылка отсутствует"),
    ("multiple_distinct_urls", "Несколько разных URL в каталоге"),
    ("name_only", "Запись только с именем"),
    ("name_only_from_2_2", "Имя из раздела 2.2 без описания"),
    ("name_only_from_section_5", "Имя из списка раздела 5"),
    ("search_url_not_upstream", "Ссылка на поиск GitHub, не на upstream"),
    ("stack_missing", "Стек не указан"),
    ("summary_missing", "Описание отсутствует"),
];

/// Подпись из таблицы или `None`, если ключ неизвестен.
pub fn lookup(table: &[(&str, &'static str)], key: &str) -> Option<&'static str> {
    table
        .iter()
        .find(|(name, _)| *name == key)
        .map(|(_, label)| *label)
}
