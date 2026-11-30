#![windows_subsystem = "windows"]
//! crc32menu — CRC32 для любого файла из контекстного меню Windows.
//!
//! Установка (без администратора):
//!     crc32menu.exe --install      (или install.bat)
//! Удаление:
//!     crc32menu.exe --uninstall    (или uninstall.bat)
//!
//! Контекстное меню вызывает:
//!     crc32menu.exe --show "файл"  -> окно со списком + CRC32 в буфер обмена
//!     crc32menu.exe --copy "файл"  -> только копирование CRC32 в буфер обмена
//!
//! Дополнительно (для скриптов):
//!     crc32menu.exe --crc "файл"   -> печатает CRC32 в stdout

mod crc;
mod gui;
mod install;
mod win;

use std::env;
use std::fs::{self, OpenOptions};
use std::io::Write;
use std::path::PathBuf;
use std::time::{Duration, SystemTime};

fn main() {
    win::set_dpi_aware();

    let args: Vec<String> = env::args_os()
        .skip(1)
        .map(|a| a.to_string_lossy().into_owned())
        .collect();

    let exe = env::current_exe()
        .map(|p| p.to_string_lossy().into_owned())
        .unwrap_or_default();

    log_event(&format!("запуск: exe={exe} args={args:?}"));

    // Если программа запущена после переноса в другую папку — чиним пути в реестре.
    install::auto_heal(&exe);

    let mut mode_install = false;
    let mut mode_uninstall = false;
    let mut mode_copy = false;
    let mut mode_crc_out = false;
    let mut files: Vec<String> = Vec::new();

    for a in &args {
        match a.as_str() {
            "--install" => mode_install = true,
            "--uninstall" => mode_uninstall = true,
            "--copy" => mode_copy = true,
            "--show" => {}
            "--crc" => mode_crc_out = true,
            "--selftest" => {
                run_selftest();
                return;
            }
            other if other.starts_with("--") => {}
            _ => files.push(a.clone()),
        }
    }

    if mode_install {
        match install::register(&exe) {
            Ok(()) => win::msgbox_info(
                "Готово!\n\n\
                 В контекстное меню (правая кнопка мыши) добавлен пункт «crc32»\n\
                 со своим значком в стиле окна.\n\n\
                 По клику открывается компактный тёмный флайаут со значением,\n\
                 а CRC32 сразу копируется в буфер обмена.\n\
                 Можно выделить сразу несколько файлов — окно будет одно.\n\n\
                 Права администратора не нужны — пункт добавлен только для текущего пользователя.",
            ),
            Err(e) => win::msgbox_error(&format!("Не удалось установить: {e}")),
        }
        return;
    }

    if mode_uninstall {
        match install::unregister() {
            Ok(()) => win::msgbox_info("Пункт «crc32» удалён из контекстного меню."),
            Err(e) => win::msgbox_error(&format!("Не удалось удалить: {e}")),
        }
        return;
    }

    if files.is_empty() {
        show_help(&exe);
        return;
    }

    // Режим для скриптов: напечатать CRC32 в stdout.
    if mode_crc_out {
        for f in &files {
            match crc::crc32_file(f) {
                Ok(c) => println!("{}  {}", crc::fmt(c), f),
                Err(e) => eprintln!("ОШИБКА {}: {}", f, e),
            }
        }
        return;
    }

    // Быстрое копирование без окна.
    if mode_copy {
        let mut last: Option<u32> = None;
        let mut errors: Vec<String> = Vec::new();
        for f in &files {
            match crc::crc32_file(f) {
                Ok(c) => last = Some(c),
                Err(e) => errors.push(format!("{f}: {e}")),
            }
        }
        if let Some(c) = last {
            let hex = crc::fmt(c);
            match win::copy_to_clipboard(&hex) {
                Ok(()) => log_event(&format!("--copy: {hex} -> буфер")),
                Err(e) => {
                    log_event(&format!("--copy: ошибка буфера: {e}"));
                    win::msgbox_error(&e);
                }
            }
        } else if !errors.is_empty() {
            log_event(&format!("--copy: ошибки: {errors:?}"));
            win::msgbox_error(&format!("Не удалось вычислить CRC32:\n{}", errors.join("\n")));
        }
        return;
    }

    // Основной режим: показать окно со списком.
    // Проводник запускает команду по одному файлу на процесс; объединяем вызовы
    // одного «клика» в одно окно через временный файл-очередь.
    let selected = collect_for_show(files);
    if selected.is_empty() {
        // Мы — «ведомый» процесс: файл уже добавлен в очередь, окно покажет лидер.
        return;
    }

    let mut items: Vec<gui::GuiItem> = Vec::new();
    let mut errors: Vec<String> = Vec::new();
    for f in &selected {
        match crc::crc32_file(f) {
            Ok(c) => items.push(gui::GuiItem {
                crc: crc::fmt(c),
                path: f.clone(),
            }),
            Err(e) => errors.push(format!("{f}: {e}")),
        }
    }

    if items.is_empty() {
        log_event(&format!("--show: не удалось вычислить: {errors:?}"));
        win::msgbox_error(&format!("Не удалось вычислить CRC32:\n{}", errors.join("\n")));
        return;
    }
    log_event(&format!(
        "--show: показываю окно, файлов={}, ошибок={}",
        items.len(),
        errors.len()
    ));
    if !errors.is_empty() {
        // Часть файлов не удалась (например, нет прав на чтение) — предупредим после закрытия окна.
        let msg = format!("Не удалось обработать:\n{}", errors.join("\n"));
        gui::run_gui(items);
        win::msgbox_info(&msg);
        return;
    }

    gui::run_gui(items);
    log_event("окно закрыто");
}

/// Собрать полный список файлов одного клика правой кнопкой.
///
/// Проводник вызывает команду отдельно для каждого выделенного файла, поэтому
/// первый процесс становится «лидером»: пишет свой файл в очередь, ждёт ~0.9 с,
/// пока остальные процессы допишут свои пути, и показывает ОДНО окно. Остальные
/// процессы только дописывают путь и тихо завершаются.
fn collect_for_show(own_files: Vec<String>) -> Vec<String> {
    let dir = env::temp_dir().join("crc32menu_agg");
    if fs::create_dir_all(&dir).is_err() {
        log_event("create_dir_all не удался — показываю только свой файл");
        return own_files; // запасной путь — показать только свой файл
    }
    let lock = dir.join("leader.lock");
    let queue = dir.join("queue.txt");
    let token = std::process::id().to_string();

    // Пытаемся стать лидером (create_new — атомарно).
    let mut leader = false;
    for attempt in 0..2 {
        if let Ok(mut f) = OpenOptions::new().write(true).create_new(true).open(&lock) {
            let _ = f.write_all(token.as_bytes());
            let _ = f.flush();
            leader = true;
            log_event("стал лидером");
            break;
        }
        // Блокировка осталась от упавшего/закрытого процесса?
        let pid = fs::read_to_string(&lock)
            .ok()
            .and_then(|s| s.trim().parse::<u32>().ok());
        let old = fs::metadata(&lock)
            .ok()
            .and_then(|m| m.modified().ok())
            .map(|t| {
                SystemTime::now()
                    .duration_since(t)
                    .map(|d| d.as_secs() > 45)
                    .unwrap_or(true)
            })
            .unwrap_or(false);
        let dead = pid.map(|p| !win::process_alive(p)).unwrap_or(false);
        log_event(&format!(
            "попытка {attempt}: lock занят pid={pid:?}, старый={old}, мёртвый={dead}"
        ));
        if old || dead {
            let _ = fs::remove_file(&lock);
            continue; // пробуем снова стать лидером
        }
        break; // живой лидер — работаем как ведомый
    }

    if leader {
        append_lines(&queue, &token, &own_files);
        // Ждём, пока остальные выделенные файлы допишут свои пути.
        std::thread::sleep(Duration::from_millis(500));

        let mut result: Vec<String> = Vec::new();
        if let Ok(content) = fs::read_to_string(&queue) {
            let prefix = format!("{token}\t");
            for line in content.lines() {
                if let Some(rest) = line.strip_prefix(&prefix) {
                    if !rest.is_empty() && !result.iter().any(|x| x == rest) {
                        result.push(rest.to_string());
                    }
                }
            }
        }
        let _ = fs::remove_file(&queue);
        let _ = fs::remove_file(&lock);
        log_event(&format!("лидер собрал файлов: {}", result.len()));
        if result.is_empty() {
            result = own_files;
        }
        result
    } else {
        // Ведомый: узнаём токен лидера и дописываем пути.
        let mut leader_token = String::new();
        for _ in 0..80 {
            if let Ok(c) = fs::read_to_string(&lock) {
                let t = c.trim().to_string();
                if !t.is_empty() {
                    leader_token = t;
                    break;
                }
            }
            std::thread::sleep(Duration::from_millis(25));
        }
        if leader_token.is_empty() {
            log_event("токен лидера не найден — показываю своё окно");
            return own_files; // лидер исчез — покажем своё окно
        }
        if append_lines(&queue, &leader_token, &own_files) {
            log_event(&format!(
                "ведомый дописал {} файл(ов) лидеру {}",
                own_files.len(),
                leader_token
            ));
            Vec::new()
        } else {
            log_event("ведомый не смог дописать в очередь — показываю своё окно");
            own_files
        }
    }
}

fn log_event(msg: &str) {
    let dir = env::var_os("LOCALAPPDATA")
        .map(PathBuf::from)
        .unwrap_or_else(env::temp_dir)
        .join("crc32menu");
    if fs::create_dir_all(&dir).is_err() {
        return;
    }
    let path = dir.join("crc32menu.log");
    if let Ok(m) = fs::metadata(&path) {
        if m.len() > 1_000_000 {
            let _ = fs::remove_file(&path);
        }
    }
    if let Ok(mut f) = OpenOptions::new().create(true).append(true).open(&path) {
        let ts = SystemTime::now()
            .duration_since(SystemTime::UNIX_EPOCH)
            .map(|d| d.as_secs())
            .unwrap_or(0);
        let _ = writeln!(f, "[{ts} pid={}] {msg}", std::process::id());
    }
}

fn append_lines(queue: &PathBuf, token: &str, files: &[String]) -> bool {
    match OpenOptions::new().create(true).append(true).open(queue) {
        Ok(mut f) => {
            for file in files {
                let _ = writeln!(f, "{token}\t{file}");
            }
            let _ = f.flush();
            true
        }
        Err(_) => false,
    }
}

fn show_help(exe: &str) {
    let registered = install::is_registered(exe);
    let status = if registered {
        "Статус: пункт «CRC32» УСТАНОВЛЕН в контекстном меню (для текущего пользователя)."
    } else {
        "Статус: пункт «CRC32» НЕ установлен.\nУстановите: запустите install.bat (или crc32menu.exe --install)."
    };
    let text = format!(
        "CRC32 — контрольные суммы файлов из контекстного меню.\n\n\
         {status}\n\n\
         Использование:\n\
         • ПКМ по файлу (можно выделить несколько) → «crc32»:\n\
         \u{20}\u{20}открывается компактный флайаут со значением,\n\
         \u{20}\u{20}CRC32 сразу копируется в буфер обмена.\n\n\
         Перенос на другой компьютер: скопируйте папку целиком и запустите install.bat.\n\
         Права администратора не нужны.\n\n\
         Для скриптов: crc32menu.exe --crc \"файл\"\n\
         Удаление: uninstall.bat (или crc32menu.exe --uninstall)"
    );
    win::msgbox_info(&text);
}

fn run_selftest() {
    let cases: [(&[u8], u32); 4] = [
        (b"", 0x0000_0000),
        (b"a", 0xE8B7_BE43),
        (b"123456789", 0xCBF4_3926),
        (b"The quick brown fox jumps over the lazy dog", 0x414F_A339),
    ];
    let mut all = true;
    for (data, exp) in cases {
        let got = crc::crc32_bytes(data);
        println!(
            "crc32({:?}) = {:08X}, ожидалось {:08X} — {}",
            String::from_utf8_lossy(data),
            got,
            exp,
            if got == exp { "OK" } else { "ОШИБКА" }
        );
        all &= got == exp;
    }
    println!("{}", if all { "SELFTEST PASS" } else { "SELFTEST FAIL" });
}