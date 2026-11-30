//! Установка/удаление пункта в контекстном меню Windows.
//!
//! Всё пишется в HKEY_CURRENT_USER\Software\Classes\... — этот раздел является
//! пользовательской частью HKEY_CLASSES_ROOT, поэтому НЕ требует прав администратора.
//!
//! Один плоский пункт (каскадные подменю на части сборок Windows не раскрываются):
//!
//!   HKCU\Software\Classes\*\shell\CRC32Show  -> "CRC32 — показать и скопировать"
//!
//! Проводник вызывает команду отдельно для каждого выделенного файла,
//! поэтому при мультивыделении процессы кооперируются (см. main.rs), чтобы
//! показать одно общее окно.

use crate::win::{
    refresh_shell, reg_close, reg_create_key, reg_delete_tree, reg_get_sz, reg_open_key, reg_set_sz,
    HKEY_CURRENT_USER, KEY_READ,
};

/// Старый каскадный ключ — удаляем при установке/удалении как миграцию.
const ROOT_OLD: &str = r"Software\Classes\*\shell\CRC32Menu";
/// Старый второй пункт «только скопировать» — больше не нужен.
const KEY_COPY_OLD: &str = r"Software\Classes\*\shell\CRC32Copy";

pub const KEY_SHOW: &str = r"Software\Classes\*\shell\CRC32Show";

const TITLE_SHOW: &str = "crc32";

fn reg_err(e: u32) -> String {
    format!("Ошибка записи в реестр (код {e:#x}). Попробуйте запустить install.bat ещё раз.")
}

fn expected_command(exe: &str, flag: &str) -> String {
    format!(r#""{exe}" {flag} "%1""#)
}

/// Значок пункта меню: рядом с exe лежит crc32.ico в стиле окна.
/// Если файла нет — используется иконка самого exe.
fn icon_value(exe: &str) -> String {
    if let Some(dir) = std::path::Path::new(exe).parent() {
        let ico = dir.join("crc32.ico");
        if ico.exists() {
            let s = ico.to_string_lossy().into_owned();
            return if s.contains(' ') { format!("\"{s}\"") } else { s };
        }
    }
    exe.to_string()
}

fn write_verb(key_path: &str, title: &str, exe: &str, flag: &str, icon: &str) -> Result<(), String> {
    let h = reg_create_key(HKEY_CURRENT_USER, key_path).map_err(reg_err)?;
    let r1 = reg_set_sz(h, "MUIVerb", title);
    let r2 = reg_set_sz(h, "Icon", icon);
    reg_close(h);
    r1.map_err(reg_err)?;
    r2.map_err(reg_err)?;

    let cmd = expected_command(exe, flag);
    let hc = reg_create_key(HKEY_CURRENT_USER, &format!(r"{key_path}\command")).map_err(reg_err)?;
    let r = reg_set_sz(hc, "", &cmd);
    reg_close(hc);
    r.map_err(reg_err)?;

    // Убрать на всякий случай старые значения (миграция с версий с подменю).
    let h2 = reg_create_key(HKEY_CURRENT_USER, key_path).map_err(reg_err)?;
    let _ = reg_delete_tree(h2, "shell");
    reg_close(h2);

    Ok(())
}

/// Зарегистрировать пункт меню для текущего пользователя.
pub fn register(exe: &str) -> Result<(), String> {
    if exe.is_empty() || !std::path::Path::new(exe).exists() {
        return Err("Не удалось определить путь к crc32menu.exe.".to_string());
    }

    // Миграция: убрать старые варианты (каскадное меню и пункт «только копировать»).
    let _ = reg_delete_tree(HKEY_CURRENT_USER, ROOT_OLD);
    let _ = reg_delete_tree(HKEY_CURRENT_USER, KEY_COPY_OLD);

    write_verb(KEY_SHOW, TITLE_SHOW, exe, "--show", &icon_value(exe))?;

    refresh_shell();
    Ok(())
}

/// Удалить пункт меню (и старые ключи, если остались).
pub fn unregister() -> Result<(), String> {
    let _ = reg_delete_tree(HKEY_CURRENT_USER, ROOT_OLD);
    let _ = reg_delete_tree(HKEY_CURRENT_USER, KEY_COPY_OLD);
    reg_delete_tree(HKEY_CURRENT_USER, KEY_SHOW)
        .map_err(|e| format!("Не удалось удалить пункт из реестра (код {e:#x})."))?;
    refresh_shell();
    Ok(())
}

/// Проверить, что пункт меню указывает на этот exe и использует актуальные
/// подпись/значок (а не старые значения).
pub fn is_registered(exe: &str) -> bool {
    // Команда
    let path = format!(r"{KEY_SHOW}\command");
    match reg_open_key(HKEY_CURRENT_USER, &path, KEY_READ) {
        Ok(h) => {
            let v = reg_get_sz(h, "").unwrap_or_default();
            reg_close(h);
            if v != expected_command(exe, "--show") {
                return false;
            }
        }
        Err(_) => return false,
    }

    // Подпись и значок
    match reg_open_key(HKEY_CURRENT_USER, KEY_SHOW, KEY_READ) {
        Ok(h) => {
            let title = reg_get_sz(h, "MUIVerb").unwrap_or_default();
            let icon = reg_get_sz(h, "Icon").unwrap_or_default();
            reg_close(h);
            title == TITLE_SHOW && icon == icon_value(exe)
        }
        Err(_) => false,
    }
}

/// Авто-починка: если exe перенесли в другую папку, перезаписываем путь.
/// Вызывается при каждом запуске — тихо и без прав администратора.
///
/// Важно: «лечим» только уже установленный пункт. Если пользователь ни разу
/// не запускал install, ничего не добавляем.
pub fn auto_heal(exe: &str) {
    if exe.is_empty() {
        return;
    }
    if reg_open_key(HKEY_CURRENT_USER, KEY_SHOW, KEY_READ).is_err() {
        return; // пункт никогда не устанавливался
    }
    if !is_registered(exe) {
        let _ = register(exe);
    }
}

#[cfg(test)]
mod tests {
    use super::expected_command;

    #[test]
    fn command_quoting() {
        let cmd = expected_command(r"C:\Program Files\crc32menu.exe", "--show");
        assert_eq!(cmd, r#""C:\Program Files\crc32menu.exe" --show "%1""#);
    }
}