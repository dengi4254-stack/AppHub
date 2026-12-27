//! Запуск внешних процессов (установщики EXE/MSI, штатные деинсталляторы,
//! установленные приложения). В приложении — `ShellExecuteExW` (обычный
//! системный запуск с показом окон; UAC появляется только если его требует
//! сам установщик), в тестах — фиктивный исполнитель.

use std::path::{Path, PathBuf};

/// Что и как запустить. `args` — готовая командная строка параметров.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LaunchSpec {
    pub program: PathBuf,
    pub args: String,
    pub working_dir: Option<PathBuf>,
}

/// Открывает внешний HTTPS-URL в браузере по умолчанию через `ShellExecuteW`.
/// Ссылки принимаются только в виде https с полным доменом (без IP/localhost,
/// логина/пароля и нестандартного порта); произвольные схемы и файлы запрещены.
pub fn open_external_url(url: &str) -> Result<(), String> {
    let url = crate::downloads::policy::validate_https_url(url)?;
    let url = url.as_str();
    #[cfg(windows)]
    {
        use std::ffi::OsStr;
        use std::os::windows::ffi::OsStrExt;
        use windows_sys::Win32::UI::Shell::ShellExecuteW;
        use windows_sys::Win32::UI::WindowsAndMessaging::SW_SHOWNORMAL;

        let verb: Vec<u16> = OsStr::new("open")
            .encode_wide()
            .chain(std::iter::once(0))
            .collect();
        let target: Vec<u16> = OsStr::new(url)
            .encode_wide()
            .chain(std::iter::once(0))
            .collect();
        let result = unsafe {
            ShellExecuteW(
                std::ptr::null_mut(),
                verb.as_ptr(),
                target.as_ptr(),
                std::ptr::null(),
                std::ptr::null(),
                SW_SHOWNORMAL,
            )
        };
        // ShellExecuteW возвращает значение > 32 при успехе.
        if (result as isize) <= 32 {
            return Err(format!(
                "Не удалось открыть ссылку в браузере (код {}).",
                result as isize
            ));
        }
        Ok(())
    }
    #[cfg(not(windows))]
    {
        let _ = url;
        Err("Открытие внешних ссылок поддерживается только в Windows.".to_string())
    }
}

impl LaunchSpec {
    pub fn new(program: impl Into<PathBuf>) -> Self {
        Self {
            program: program.into(),
            args: String::new(),
            working_dir: None,
        }
    }

    pub fn with_args(mut self, args: impl Into<String>) -> Self {
        self.args = args.into();
        self
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct LaunchOutcome {
    /// Код завершения процесса; `None`, если запуск без ожидания.
    pub exit_code: Option<i64>,
}

/// Исполнитель процессов. Реализация для Windows и фиктивная для тестов.
pub trait ProcessLauncher: Send + Sync {
    fn launch(&self, spec: &LaunchSpec, wait: bool) -> Result<LaunchOutcome, String>;
}

/// Настоящий запуск через оболочку Windows (`ShellExecuteExW`).
pub struct ShellLauncher;

impl ProcessLauncher for ShellLauncher {
    fn launch(&self, spec: &LaunchSpec, wait: bool) -> Result<LaunchOutcome, String> {
        #[cfg(windows)]
        {
            shell_execute(spec, wait)
        }
        #[cfg(not(windows))]
        {
            let _ = (spec, wait);
            Err("Запуск внешних программ поддерживается только в Windows.".to_string())
        }
    }
}

/// Разрешает «голое» имя `msiexec.exe` (без пути) в системный `msiexec.exe`.
pub fn resolve_program(program: &Path) -> PathBuf {
    let text = program.to_string_lossy();
    let bare = program.components().count() == 1
        && !text.contains('\\')
        && !text.contains('/')
        && !text.contains(':');
    if bare && (text.eq_ignore_ascii_case("msiexec.exe") || text.eq_ignore_ascii_case("msiexec")) {
        let root = std::env::var("SystemRoot").unwrap_or_else(|_| "C:\\Windows".to_string());
        return PathBuf::from(root).join("System32").join("msiexec.exe");
    }
    program.to_path_buf()
}

fn split_at_space(command: &str) -> (&str, &str) {
    match command.find(char::is_whitespace) {
        Some(position) => (&command[..position], command[position..].trim()),
        None => (command, ""),
    }
}

/// Разбирает командную строку вида `"C:\Program Files\App\unins000.exe" /SILENT`
/// или `MsiExec.exe /I{ProductCode}` на программу и параметры.
pub fn split_command_line(command: &str) -> Result<(PathBuf, String), String> {
    let command = command.trim();
    if command.is_empty() {
        return Err("пустая командная строка.".to_string());
    }
    let (program, args) = if let Some(rest) = command.strip_prefix('"') {
        match rest.find('"') {
            Some(end) => (&rest[..end], rest[end + 1..].trim()),
            None => return Err("незакрытая кавычка в командной строке удаления.".to_string()),
        }
    } else {
        let lower = command.to_ascii_lowercase();
        if let Some(position) = lower.find(".exe") {
            let end = position + 4;
            if end == command.len() || command.as_bytes()[end].is_ascii_whitespace() {
                (&command[..end], command[end..].trim())
            } else {
                split_at_space(command)
            }
        } else {
            split_at_space(command)
        }
    };
    let program = program.trim();
    if program.is_empty() {
        return Err("не удалось определить программу в командной строке.".to_string());
    }
    Ok((PathBuf::from(program), args.to_string()))
}

/// Признак того, что пользователь сам отменил запуск/установщик (закрыл UAC
/// или окно деинсталлятора).
pub fn is_user_cancelled(message: &str) -> bool {
    message.contains("код 1223") || message.contains("код 1602")
}

#[cfg(windows)]
fn shell_execute(spec: &LaunchSpec, wait: bool) -> Result<LaunchOutcome, String> {
    // ShellExecuteEx — это оболочка Windows; запускаем её в отдельном потоке
    // с собственной COM STA-инициализацией, чтобы не зависеть от того, в каком
    // апартаменте находится вызывающий поток (tokio, Tauri, тестовый поток).
    let spec = spec.clone();
    std::thread::Builder::new()
        .name("apphub-shell-execute".to_string())
        .spawn(move || shell_execute_in_apartment(&spec, wait))
        .map_err(|error| format!("Не удалось создать поток для запуска программы: {error}"))?
        .join()
        .map_err(|_| "Поток запуска программы завершился непредвиденной ошибкой.".to_string())?
}

#[cfg(windows)]
fn shell_execute_in_apartment(spec: &LaunchSpec, wait: bool) -> Result<LaunchOutcome, String> {
    use windows_sys::Win32::System::Com::{
        CoInitializeEx, CoUninitialize, COINIT_APARTMENTTHREADED, COINIT_DISABLE_OLE1DDE,
    };
    let hr = unsafe {
        CoInitializeEx(
            std::ptr::null(),
            (COINIT_APARTMENTTHREADED | COINIT_DISABLE_OLE1DDE) as u32,
        )
    };
    let initialized = hr >= 0;
    let result = shell_execute_inner(spec, wait);
    if initialized {
        unsafe {
            CoUninitialize();
        }
    }
    result
}

#[cfg(windows)]
fn shell_execute_inner(spec: &LaunchSpec, wait: bool) -> Result<LaunchOutcome, String> {
    use std::ffi::OsStr;
    use std::os::windows::ffi::OsStrExt;
    use windows_sys::Win32::Foundation::{
        CloseHandle, GetLastError, ERROR_CANCELLED, ERROR_ELEVATION_REQUIRED,
    };
    use windows_sys::Win32::System::Threading::{GetExitCodeProcess, WaitForSingleObject, INFINITE};
    use windows_sys::Win32::UI::Shell::{
        ShellExecuteExW, SEE_MASK_FLAG_NO_UI, SEE_MASK_NOASYNC, SEE_MASK_NOCLOSEPROCESS,
        SHELLEXECUTEINFOW,
    };
    use windows_sys::Win32::UI::WindowsAndMessaging::SW_SHOWNORMAL;

    fn wide(value: &OsStr) -> Vec<u16> {
        value.encode_wide().chain(std::iter::once(0)).collect()
    }

    let program = resolve_program(&spec.program);
    let program_w = wide(program.as_os_str());
    let args_w = wide(OsStr::new(&spec.args));
    let dir_w: Option<Vec<u16>> = spec.working_dir.as_ref().map(|dir| wide(dir.as_os_str()));
    let mut verb = wide(OsStr::new("open"));
    let mut elevated_attempt = false;

    loop {
        let mut info: SHELLEXECUTEINFOW = unsafe { std::mem::zeroed() };
        info.cbSize = std::mem::size_of::<SHELLEXECUTEINFOW>() as u32;
        // SEE_MASK_FLAG_NO_UI: оболочка не показывает собственных модальных окон
        // с ошибками (окна самого установщика и UAC это не подавляет).
        info.fMask = SEE_MASK_NOCLOSEPROCESS | SEE_MASK_NOASYNC | SEE_MASK_FLAG_NO_UI;
        info.hwnd = std::ptr::null_mut();
        info.lpVerb = verb.as_ptr();
        info.lpFile = program_w.as_ptr();
        info.lpParameters = if spec.args.is_empty() {
            std::ptr::null()
        } else {
            args_w.as_ptr()
        };
        info.lpDirectory = match &dir_w {
            Some(dir) => dir.as_ptr(),
            None => std::ptr::null(),
        };
        info.nShow = SW_SHOWNORMAL;

        let ok = unsafe { ShellExecuteExW(&mut info) };
        if ok != 0 {
            let handle = info.hProcess;
            if !wait {
                if !handle.is_null() {
                    unsafe {
                        CloseHandle(handle);
                    }
                }
                return Ok(LaunchOutcome { exit_code: None });
            }
            if handle.is_null() {
                return Err("Не удалось получить дескриптор процесса.".to_string());
            }
            unsafe {
                WaitForSingleObject(handle, INFINITE);
            }
            let mut code: u32 = 0;
            let got = unsafe { GetExitCodeProcess(handle, &mut code) };
            unsafe {
                CloseHandle(handle);
            }
            if got == 0 {
                return Err(format!(
                    "Не удалось получить код завершения процесса (ошибка Windows {}).",
                    unsafe { GetLastError() }
                ));
            }
            return Ok(LaunchOutcome {
                exit_code: Some(code as i64),
            });
        }

        let error = unsafe { GetLastError() };
        if error == ERROR_ELEVATION_REQUIRED && !elevated_attempt {
            // Установщику нужны права администратора: показываем системный запрос
            // UAC (как при обычном двойном клике), без собственного повышения прав.
            elevated_attempt = true;
            verb = wide(OsStr::new("runas"));
            continue;
        }
        if error == ERROR_CANCELLED {
            return Err(format!(
                "Запуск отменён пользователем (код {}).",
                error
            ));
        }
        return Err(format!(
            "Не удалось запустить «{}» (ошибка Windows {}).",
            program.display(),
            error
        ));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn splits_quoted_and_unquoted_command_lines() {
        let (program, args) = split_command_line(r#""C:\Program Files\App\unins000.exe" /SILENT"#).unwrap();
        assert_eq!(program, PathBuf::from(r"C:\Program Files\App\unins000.exe"));
        assert_eq!(args, "/SILENT");

        let (program, args) = split_command_line("MsiExec.exe /I{1234-5678}").unwrap();
        assert_eq!(program, PathBuf::from("MsiExec.exe"));
        assert_eq!(args, "/I{1234-5678}");

        let (program, args) = split_command_line(r#"C:\Tools\app.exe"#).unwrap();
        assert_eq!(program, PathBuf::from(r"C:\Tools\app.exe"));
        assert_eq!(args, "");

        let (program, args) = split_command_line(r#"C:\My Tools\uninstall.exe /mode=1"#).unwrap();
        assert_eq!(program, PathBuf::from(r"C:\My Tools\uninstall.exe"));
        assert_eq!(args, "/mode=1");

        let (program, args) = split_command_line(r#""C:\App\uninstall.exe""#).unwrap();
        assert_eq!(program, PathBuf::from(r"C:\App\uninstall.exe"));
        assert_eq!(args, "");

        assert!(split_command_line("   ").is_err());
        assert!(split_command_line(r#""C:\App\uninstall.exe"#).is_err());
    }

    #[test]
    fn resolves_bare_msiexec_to_system_directory() {
        let resolved = resolve_program(Path::new("msiexec.exe"));
        assert!(resolved.is_absolute(), "{}", resolved.display());
        assert!(resolved
            .to_string_lossy()
            .to_ascii_lowercase()
            .ends_with(r"\system32\msiexec.exe"));
        assert_eq!(
            resolve_program(Path::new("MsiExec.exe")),
            resolve_program(Path::new("msiexec.exe"))
        );
        assert_eq!(
            resolve_program(Path::new(r"C:\Tools\msiexec.exe")),
            PathBuf::from(r"C:\Tools\msiexec.exe")
        );
        assert_eq!(resolve_program(Path::new(r"C:\Tools\app.exe")), PathBuf::from(r"C:\Tools\app.exe"));
    }

    #[test]
    fn open_external_url_rejects_unsafe_schemes_and_hosts() {
        for url in [
            "http://github.com/dengi4254-stack/AppHub",
            "file:///C:/Windows/System32/calc.exe",
            "javascript:alert(1)",
            "https://127.0.0.1/app",
            "https://localhost/app",
            "https://user:pass@github.com/app",
            "https://github.com:8443/app",
        ] {
            let error = open_external_url(url).expect_err("небезопасный URL должен отклоняться");
            assert!(!error.is_empty(), "{url}");
        }
    }

    #[test]
    fn recognises_user_cancellation_texts() {
        assert!(is_user_cancelled("Запуск отменён пользователем (код 1223)."));
        assert!(is_user_cancelled("установщик вернул код 1602"));
        assert!(!is_user_cancelled("код 1603"));
    }

    #[cfg(windows)]
    #[test]
    fn shell_launcher_waits_and_returns_real_exit_code() {
        let root = std::env::var("SystemRoot").unwrap_or_else(|_| "C:\\Windows".to_string());
        let cmd = PathBuf::from(root).join("System32").join("cmd.exe");
        let ok = ShellLauncher
            .launch(&LaunchSpec::new(&cmd).with_args("/c exit 0"), true)
            .expect("запуск cmd /c exit 0");
        assert_eq!(ok.exit_code, Some(0));

        let code = ShellLauncher
            .launch(&LaunchSpec::new(&cmd).with_args("/c exit 7"), true)
            .expect("запуск cmd /c exit 7");
        assert_eq!(code.exit_code, Some(7));

        // Запуск без ожидания не должен блокироваться и не возвращает код.
        let detached = ShellLauncher
            .launch(&LaunchSpec::new(&cmd).with_args("/c exit 0"), false)
            .expect("запуск без ожидания");
        assert_eq!(detached.exit_code, None);

        // Несуществующая программа — ошибка, а не паника.
        let error = ShellLauncher
            .launch(&LaunchSpec::new(r"C:\definitely-missing-apphub\no-such.exe"), true)
            .expect_err("несуществующий файл должен давать ошибку");
        assert!(!error.is_empty());
    }
}
