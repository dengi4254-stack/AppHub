//! Безопасная распаковка Portable ZIP (ТЗ §13, §9.1).
//!
//! Защита от ZIP-slip / path traversal, абсолютных путей, символических ссылок,
//! дублирующихся путей, а также ограничения на число файлов и распакованный
//! размер. Архив с любой подозрительной записью отклоняется целиком; частично
//! распакованную папку удаляет вызывающий код.

use std::collections::HashSet;
use std::fs::{self, File};
use std::io::{self, Read};
use std::path::{Component, Path, PathBuf};
use zip::ZipArchive;

/// Явно подозрительный «сырой» путь в архиве: абсолютный, с буквой диска,
/// двоеточием (ADS/диск) или компонентом `..`. `enclosed_name()` из `zip`
/// умеет отбрасывать ведущий `/` или `C:`, а нам нужно отклонять такие архивы.
fn has_unsafe_raw_path(name: &str) -> bool {
    if name.is_empty() || name.starts_with('/') || name.starts_with('\\') {
        return true;
    }
    let bytes = name.as_bytes();
    if bytes.len() >= 2 && bytes[0].is_ascii_alphabetic() && bytes[1] == b':' {
        return true;
    }
    name.split(['/', '\\'])
        .any(|part| part == ".." || part.contains(':'))
}

#[derive(Debug, Clone)]
pub struct ExtractLimits {
    /// Максимум записей в архиве.
    pub max_files: usize,
    /// Максимум суммарного распакованного объёма (байт).
    pub max_total_bytes: u64,
    /// Максимум одного распакованного файла (байт).
    pub max_file_bytes: u64,
}

impl Default for ExtractLimits {
    fn default() -> Self {
        Self {
            max_files: 5_000,
            max_total_bytes: 4 * 1024 * 1024 * 1024,
            max_file_bytes: 2 * 1024 * 1024 * 1024,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct ExtractSummary {
    pub files: u64,
    pub dirs: u64,
    pub bytes: u64,
}

/// Распаковывает ZIP в `target_dir`, проверяя каждую запись.
pub fn extract_zip_safely(
    zip_path: &Path,
    target_dir: &Path,
    limits: &ExtractLimits,
) -> Result<ExtractSummary, String> {
    let file = File::open(zip_path)
        .map_err(|error| format!("Не удалось открыть архив {}: {error}", zip_path.display()))?;
    let mut archive = ZipArchive::new(file)
        .map_err(|error| format!("Файл {} не является корректным ZIP-архивом: {error}", zip_path.display()))?;

    // `zip` 9 хранит записи в IndexMap по имени и при обычном обходе молча
    // схлопывает дубликаты, поэтому проверяем центральный каталог явно.
    if archive.has_duplicate_names() {
        return Err(
            "Архив содержит повторяющийся путь (дублирующиеся имена файлов в центральном каталоге) — распаковка отклонена."
                .to_string(),
        );
    }

    let entries = archive.len();
    if entries > limits.max_files {
        return Err(format!(
            "В архиве {entries} записей — больше допустимого предела ({}); распаковка отклонена.",
            limits.max_files
        ));
    }

    fs::create_dir_all(target_dir)
        .map_err(|error| format!("Не удалось создать папку установки {}: {error}", target_dir.display()))?;
    let target_root = fs::canonicalize(target_dir)
        .map_err(|error| format!("Не удалось определить путь папки установки: {error}"))?;

    let mut summary = ExtractSummary::default();
    let mut seen: HashSet<String> = HashSet::new();
    for index in 0..entries {
        let mut entry = archive
            .by_index(index)
            .map_err(|error| format!("Не удалось прочитать запись архива №{}: {error}", index + 1))?;
        let raw_name = entry
            .name()
            .map(|name| name.to_string())
            .unwrap_or_else(|_| "<нечитаемое имя>".to_string());

        // 1. Символические ссылки запрещены.
        let unix_type = entry.unix_mode().unwrap_or(0) & 0o170000;
        if entry.is_symlink() || unix_type == 0o120000 {
            return Err(format!(
                "Архив содержит символическую ссылку «{raw_name}» — распаковка отклонена."
            ));
        }

        // 2. Путь должен быть относительным, без `..`, диска, ADS и выхода
        // за пределы папки назначения.
        if has_unsafe_raw_path(&raw_name) {
            return Err(format!(
                "Архив содержит недопустимый путь «{raw_name}» (выход за пределы папки назначения или абсолютный путь) — распаковка отклонена."
            ));
        }
        let Some(relative) = entry.enclosed_name() else {
            return Err(format!(
                "Архив содержит недопустимый путь «{raw_name}» (выход за пределы папки назначения) — распаковка отклонена."
            ));
        };
        let mut clean = PathBuf::new();
        for component in relative.components() {
            match component {
                Component::Normal(part) => clean.push(part),
                Component::CurDir => {}
                _ => {
                    return Err(format!(
                        "Архив содержит недопустимый путь «{raw_name}» — распаковка отклонена."
                    ));
                }
            }
        }
        if clean.as_os_str().is_empty() {
            continue;
        }
        let seen_key = clean.to_string_lossy().replace('/', "\\").to_lowercase();
        if !seen.insert(seen_key) {
            return Err(format!(
                "Архив содержит повторяющийся путь «{}» — распаковка отклонена.",
                clean.display()
            ));
        }
        let destination = target_root.join(&clean);
        if !destination.starts_with(&target_root) {
            return Err(format!(
                "Путь «{raw_name}» выходит за пределы папки назначения — распаковка отклонена."
            ));
        }

        if entry.is_dir() {
            fs::create_dir_all(&destination).map_err(|error| {
                format!("Не удалось создать папку «{}»: {error}", clean.display())
            })?;
            summary.dirs += 1;
            continue;
        }

        if let Some(parent) = destination.parent() {
            fs::create_dir_all(parent).map_err(|error| {
                format!("Не удалось создать папку «{}»: {error}", parent.display())
            })?;
        }
        if destination.exists() {
            return Err(format!(
                "Архив содержит повторяющийся путь «{}» — распаковка отклонена.",
                clean.display()
            ));
        }

        // 3. Ограничение на размер одного файла и общий распакованный объём.
        let remaining_total = limits.max_total_bytes.saturating_sub(summary.bytes);
        let budget = limits.max_file_bytes.min(remaining_total);
        let mut output = File::create(&destination).map_err(|error| {
            format!("Не удалось создать файл «{}»: {error}", clean.display())
        })?;
        let copied = io::copy(&mut (&mut entry).take(budget.saturating_add(1)), &mut output)
            .map_err(|error| format!("Ошибка распаковки «{raw_name}»: {error}"))?;
        if copied > limits.max_file_bytes {
            return Err(format!(
                "Файл «{raw_name}» больше допустимого размера ({} байт) — распаковка отклонена.",
                limits.max_file_bytes
            ));
        }
        if summary.bytes + copied > limits.max_total_bytes {
            return Err(format!(
                "Распакованный размер архива превышает допустимый предел ({} байт) — распаковка отклонена.",
                limits.max_total_bytes
            ));
        }
        summary.bytes += copied;
        summary.files += 1;
    }
    Ok(summary)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Write;
    use zip::write::SimpleFileOptions;
    use zip::ZipWriter;

    static SEQ: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);

    fn temp_root(name: &str) -> PathBuf {
        let seq = SEQ.fetch_add(1, std::sync::atomic::Ordering::SeqCst) + 1;
        let dir = std::env::temp_dir().join(format!(
            "apphub-archive-test-{}-{seq}-{name}",
            std::process::id()
        ));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        dir
    }

    fn make_zip(path: &Path, files: &[(&str, &[u8])]) {
        let file = File::create(path).unwrap();
        let mut writer = ZipWriter::new(file);
        let options = SimpleFileOptions::default();
        for (name, data) in files {
            writer.start_file(*name, options).unwrap();
            writer.write_all(data).unwrap();
        }
        writer.finish().unwrap();
    }

    /// Минимальный ZIP без компрессии и без проверок имени: позволяет собрать
    /// архив с `..`, абсолютными путями и дубликатами, которые `ZipWriter`
    /// больше не пропускает.
    fn crc32(data: &[u8]) -> u32 {
        let mut crc = 0xFFFF_FFFFu32;
        for byte in data {
            crc ^= u32::from(*byte);
            for _ in 0..8 {
                crc = if crc & 1 != 0 {
                    (crc >> 1) ^ 0xEDB8_8320
                } else {
                    crc >> 1
                };
            }
        }
        !crc
    }

    fn make_raw_zip(path: &Path, entries: &[(&str, &[u8])]) {
        let mut out: Vec<u8> = Vec::new();
        let mut central: Vec<u8> = Vec::new();
        for (name, data) in entries {
            let name_bytes = name.as_bytes();
            let crc = crc32(data);
            let offset = out.len() as u32;
            let size = data.len() as u32;
            // Local file header
            out.extend_from_slice(&0x0403_4b50u32.to_le_bytes());
            out.extend_from_slice(&20u16.to_le_bytes());
            out.extend_from_slice(&0x0800u16.to_le_bytes());
            out.extend_from_slice(&0u16.to_le_bytes());
            out.extend_from_slice(&0u16.to_le_bytes());
            out.extend_from_slice(&0u16.to_le_bytes());
            out.extend_from_slice(&crc.to_le_bytes());
            out.extend_from_slice(&size.to_le_bytes());
            out.extend_from_slice(&size.to_le_bytes());
            out.extend_from_slice(&(name_bytes.len() as u16).to_le_bytes());
            out.extend_from_slice(&0u16.to_le_bytes());
            out.extend_from_slice(name_bytes);
            out.extend_from_slice(data);
            // Central directory header
            central.extend_from_slice(&0x0201_4b50u32.to_le_bytes());
            central.extend_from_slice(&20u16.to_le_bytes());
            central.extend_from_slice(&20u16.to_le_bytes());
            central.extend_from_slice(&0x0800u16.to_le_bytes());
            central.extend_from_slice(&0u16.to_le_bytes());
            central.extend_from_slice(&0u16.to_le_bytes());
            central.extend_from_slice(&0u16.to_le_bytes());
            central.extend_from_slice(&crc.to_le_bytes());
            central.extend_from_slice(&size.to_le_bytes());
            central.extend_from_slice(&size.to_le_bytes());
            central.extend_from_slice(&(name_bytes.len() as u16).to_le_bytes());
            central.extend_from_slice(&0u16.to_le_bytes());
            central.extend_from_slice(&0u16.to_le_bytes());
            central.extend_from_slice(&0u16.to_le_bytes());
            central.extend_from_slice(&0u16.to_le_bytes());
            central.extend_from_slice(&0u32.to_le_bytes());
            central.extend_from_slice(&offset.to_le_bytes());
            central.extend_from_slice(name_bytes);
        }
        let central_offset = out.len() as u32;
        let central_size = central.len() as u32;
        out.extend_from_slice(&central);
        // End of central directory
        out.extend_from_slice(&0x0605_4b50u32.to_le_bytes());
        out.extend_from_slice(&0u16.to_le_bytes());
        out.extend_from_slice(&0u16.to_le_bytes());
        out.extend_from_slice(&(entries.len() as u16).to_le_bytes());
        out.extend_from_slice(&(entries.len() as u16).to_le_bytes());
        out.extend_from_slice(&central_size.to_le_bytes());
        out.extend_from_slice(&central_offset.to_le_bytes());
        out.extend_from_slice(&0u16.to_le_bytes());
        fs::write(path, out).unwrap();
    }

    #[test]
    fn extracts_regular_archive_with_nested_dirs() {
        let root = temp_root("ok");
        let zip_path = root.join("app.zip");
        make_zip(
            &zip_path,
            &[
                ("App.exe", b"MZ fake exe"),
                ("data/sub/config.txt", b"key=value"),
                ("empty.txt", b""),
            ],
        );
        let target = root.join("target");
        let summary = extract_zip_safely(&zip_path, &target, &ExtractLimits::default()).unwrap();
        assert_eq!(summary.files, 3);
        assert_eq!(summary.bytes, 11 + 9);
        assert_eq!(fs::read(target.join("App.exe")).unwrap(), b"MZ fake exe");
        assert_eq!(fs::read(target.join("data").join("sub").join("config.txt")).unwrap(), b"key=value");
        assert_eq!(fs::read(target.join("empty.txt")).unwrap(), b"");
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn rejects_path_traversal_and_absolute_paths() {
        let root = temp_root("slip");
        for (index, bad_name) in [
            "../evil.txt",
            "data/../../evil.txt",
            "/abs/evil.txt",
            r"..\evil.txt",
            r"C:\Windows\evil.txt",
            "C:/Windows/evil.txt",
        ]
        .iter()
        .enumerate()
        {
            let zip_path = root.join(format!("bad{index}.zip"));
            make_raw_zip(&zip_path, &[("ok.txt", b"ok"), (bad_name, b"evil")]);
            let target = root.join(format!("target{index}"));
            let error = extract_zip_safely(&zip_path, &target, &ExtractLimits::default())
                .expect_err("опасный путь должен отклоняться");
            assert!(
                error.contains("недопустимый путь") || error.contains("выходит за пределы"),
                "{bad_name} → {error}"
            );
            assert!(!root.join("evil.txt").exists(), "файл не должен появиться вне папки");
            assert!(!root.join("abs").exists());
            assert!(!root.join("Windows").exists());
        }
        // Безопасный относительный путь с вложенной папкой по-прежнему принимается.
        let ok_zip = root.join("nested.zip");
        make_raw_zip(&ok_zip, &[("data/nested/ok.txt", b"ok")]);
        let summary = extract_zip_safely(&ok_zip, &root.join("nested-target"), &ExtractLimits::default())
            .expect("обычный вложенный путь должен приниматься");
        assert_eq!(summary.files, 1);
        assert!(root.join("nested-target").join("data").join("nested").join("ok.txt").is_file());
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn rejects_symlink_entries() {
        let root = temp_root("symlink");
        let zip_path = root.join("link.zip");
        {
            let file = File::create(&zip_path).unwrap();
            let mut writer = ZipWriter::new(file);
            writer
                .add_symlink("App.exe", r"C:\Windows\System32\cmd.exe", SimpleFileOptions::default())
                .unwrap();
            writer.finish().unwrap();
        }
        let error = extract_zip_safely(&zip_path, &root.join("target"), &ExtractLimits::default())
            .expect_err("символическая ссылка должна отклоняться");
        assert!(error.contains("символическую ссылку"), "{error}");
        assert!(!root.join("target").join("App.exe").exists());
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn enforces_file_count_and_size_limits() {
        let root = temp_root("limits");
        let zip_path = root.join("many.zip");
        make_zip(&zip_path, &[("a.txt", b"aaa"), ("b.txt", b"bbb"), ("c.txt", b"ccc")]);

        let small_count = ExtractLimits { max_files: 2, ..ExtractLimits::default() };
        let error = extract_zip_safely(&zip_path, &root.join("t1"), &small_count).unwrap_err();
        assert!(error.contains("больше допустимого предела"), "{error}");
        assert!(!root.join("t1").exists(), "до распаковки папка не создаётся");

        let small_total = ExtractLimits { max_total_bytes: 5, ..ExtractLimits::default() };
        let error = extract_zip_safely(&zip_path, &root.join("t2"), &small_total).unwrap_err();
        assert!(error.contains("превышает допустимый предел"), "{error}");

        let small_file = ExtractLimits { max_file_bytes: 2, ..ExtractLimits::default() };
        let error = extract_zip_safely(&zip_path, &root.join("t3"), &small_file).unwrap_err();
        assert!(error.contains("больше допустимого размера"), "{error}");
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn rejects_duplicate_file_entries_and_non_zip() {
        let root = temp_root("dup");
        let zip_path = root.join("dup.zip");
        make_raw_zip(&zip_path, &[("same.txt", b"first"), ("same.txt", b"second")]);
        let error = extract_zip_safely(&zip_path, &root.join("t1"), &ExtractLimits::default())
            .expect_err("дубликат пути должен отклоняться");
        assert!(error.contains("повторяющийся путь"), "{error}");

        // Дубликат с точностью до регистра (Windows-регистронезависимая ФС).
        let case_zip = root.join("case.zip");
        make_raw_zip(&case_zip, &[("Same.txt", b"first"), ("same.txt", b"second")]);
        let error = extract_zip_safely(&case_zip, &root.join("t-case"), &ExtractLimits::default())
            .expect_err("дубликат пути в другом регистре должен отклоняться");
        assert!(error.contains("повторяющийся путь"), "{error}");

        let broken = root.join("broken.zip");
        fs::write(&broken, b"this is not a zip archive").unwrap();
        let error = extract_zip_safely(&broken, &root.join("t2"), &ExtractLimits::default())
            .expect_err("битый архив должен отклоняться");
        assert!(error.contains("не является корректным ZIP-архивом"), "{error}");
        let _ = fs::remove_dir_all(&root);
    }
}
