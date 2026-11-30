//! Минимальный слой Win32 API: прямые объявления extern "system" без внешних крейтов.
//! Нужен только для: буфер обмена, реестр (HKCU, без админа), MessageBox, окно с ComboBox,
//! уведомление оболочки Explorer (SHChangeNotify).

#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, dead_code)]

use std::ffi::c_void;
use std::os::raw::{c_int, c_long};

pub type HANDLE = *mut c_void;
pub type HWND = *mut c_void;
pub type HINSTANCE = *mut c_void;
pub type HKEY = *mut c_void;
pub type HMENU = *mut c_void;
pub type HICON = *mut c_void;
pub type HGDIOBJ = *mut c_void;
pub type WPARAM = usize;
pub type LPARAM = isize;
pub type LRESULT = isize;
pub type BOOL = c_int;
pub type LONG = c_long;
pub type UINT = u32;
pub type LPCWSTR = *const u16;
pub type LPWSTR = *mut u16;

pub type HDC = *mut c_void;
pub type HFONT = *mut c_void;
pub type HBRUSH = *mut c_void;
pub type HPEN = *mut c_void;
pub type HBITMAP = *mut c_void;
pub type HRGN = *mut c_void;

pub type WNDPROC = unsafe extern "system" fn(HWND, UINT, WPARAM, LPARAM) -> LRESULT;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct POINT {
    pub x: LONG,
    pub y: LONG,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RECT {
    pub left: LONG,
    pub top: LONG,
    pub right: LONG,
    pub bottom: LONG,
}

#[repr(C)]
pub struct PAINTSTRUCT {
    pub hdc: HDC,
    pub fErase: BOOL,
    pub rcPaint: RECT,
    pub fRestore: BOOL,
    pub fIncUpdate: BOOL,
    pub rgbReserved: [u8; 32],
}

#[repr(C)]
pub struct TRACKMOUSEEVENT {
    pub cbSize: u32,
    pub dwFlags: u32,
    pub hwndTrack: HWND,
    pub dwHoverTime: u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MSG {
    pub hwnd: HWND,
    pub message: UINT,
    pub wParam: WPARAM,
    pub lParam: LPARAM,
    pub time: u32,
    pub pt: POINT,
}

#[repr(C)]
pub struct WNDCLASSW {
    pub style: u32,
    pub lpfnWndProc: WNDPROC,
    pub cbClsExtra: c_int,
    pub cbWndExtra: c_int,
    pub hInstance: HINSTANCE,
    pub hIcon: HICON,
    pub hCursor: HICON,
    pub hbrBackground: HGDIOBJ,
    pub lpszMenuName: LPCWSTR,
    pub lpszClassName: LPCWSTR,
}

#[link(name = "kernel32")]
extern "system" {
    pub fn GetModuleHandleW(lpModuleName: LPCWSTR) -> HINSTANCE;
    pub fn GetLastError() -> u32;
    pub fn GlobalAlloc(uFlags: u32, dwBytes: usize) -> HANDLE;
    pub fn GlobalLock(hMem: HANDLE) -> *mut c_void;
    pub fn GlobalUnlock(hMem: HANDLE) -> BOOL;
    pub fn GlobalFree(hMem: HANDLE) -> HANDLE;
    pub fn OpenProcess(dwDesiredAccess: u32, bInheritHandle: BOOL, dwProcessId: u32) -> HANDLE;
    pub fn GetExitCodeProcess(hProcess: HANDLE, lpExitCode: *mut u32) -> BOOL;
    pub fn CloseHandle(hObject: HANDLE) -> BOOL;
    pub fn GetCurrentThreadId() -> u32;
}

#[link(name = "user32")]
extern "system" {
    pub fn MessageBoxW(hWnd: HWND, lpText: LPCWSTR, lpCaption: LPCWSTR, uType: u32) -> c_int;
    pub fn RegisterClassW(lpWndClass: *const WNDCLASSW) -> u16;
    pub fn CreateWindowExW(
        dwExStyle: u32,
        lpClassName: LPCWSTR,
        lpWindowName: LPCWSTR,
        dwStyle: u32,
        x: c_int,
        y: c_int,
        nWidth: c_int,
        nHeight: c_int,
        hWndParent: HWND,
        hMenu: HMENU,
        hInstance: HINSTANCE,
        lpParam: *mut c_void,
    ) -> HWND;
    pub fn DefWindowProcW(hWnd: HWND, Msg: UINT, wParam: WPARAM, lParam: LPARAM) -> LRESULT;
    pub fn DestroyWindow(hWnd: HWND) -> BOOL;
    pub fn PostQuitMessage(nExitCode: c_int);
    pub fn GetMessageW(lpMsg: *mut MSG, hWnd: HWND, wMsgFilterMin: UINT, wMsgFilterMax: UINT) -> BOOL;
    pub fn TranslateMessage(lpMsg: *const MSG) -> BOOL;
    pub fn DispatchMessageW(lpMsg: *const MSG) -> LRESULT;
    pub fn GetSystemMetrics(nIndex: c_int) -> c_int;
    pub fn LoadCursorW(hInstance: HINSTANCE, lpCursorName: LPCWSTR) -> HICON;
    pub fn SendMessageW(hWnd: HWND, Msg: UINT, wParam: WPARAM, lParam: LPARAM) -> LRESULT;
    pub fn SetWindowTextW(hWnd: HWND, lpString: LPCWSTR) -> BOOL;
    pub fn SetWindowLongPtrW(hWnd: HWND, nIndex: c_int, dwNewLong: isize) -> isize;
    pub fn GetWindowLongPtrW(hWnd: HWND, nIndex: c_int) -> isize;
    pub fn SetTimer(hWnd: HWND, nIDEvent: usize, uElapse: UINT, lpTimerFunc: *const c_void) -> usize;
    pub fn ShowWindow(hWnd: HWND, nCmdShow: c_int) -> BOOL;
    pub fn SetWindowPos(
        hWnd: HWND,
        hWndInsertAfter: HWND,
        X: c_int,
        Y: c_int,
        cx: c_int,
        cy: c_int,
        uFlags: UINT,
    ) -> BOOL;
    pub fn SetForegroundWindow(hWnd: HWND) -> BOOL;
    pub fn GetForegroundWindow() -> HWND;
    pub fn SetFocus(hWnd: HWND) -> HWND;
    pub fn AttachThreadInput(idAttach: u32, idAttachTo: u32, fAttach: BOOL) -> BOOL;
    pub fn GetWindowThreadProcessId(hWnd: HWND, lpdwProcessId: *mut u32) -> u32;
    pub fn GetDpiForWindow(hWnd: HWND) -> u32;
    pub fn GetKeyState(nVirtKey: c_int) -> i16;
    pub fn BeginPaint(hWnd: HWND, lpPaint: *mut PAINTSTRUCT) -> HDC;
    pub fn EndPaint(hWnd: HWND, lpPaint: *const PAINTSTRUCT) -> BOOL;
    pub fn GetClientRect(hWnd: HWND, lpRect: *mut RECT) -> BOOL;
    pub fn GetWindowRect(hWnd: HWND, lpRect: *mut RECT) -> BOOL;
    pub fn InvalidateRect(hWnd: HWND, lpRect: *const RECT, bErase: BOOL) -> BOOL;
    pub fn SetWindowRgn(hWnd: HWND, hRgn: HRGN, bRedraw: BOOL) -> c_int;
    pub fn TrackMouseEvent(lpEventTrack: *mut TRACKMOUSEEVENT) -> BOOL;
    pub fn ReleaseCapture() -> BOOL;
    pub fn SetCursor(hCursor: HICON) -> HICON;
    pub fn KillTimer(hWnd: HWND, uIDEvent: usize) -> BOOL;
    pub fn SetProcessDpiAwarenessContext(value: HANDLE) -> BOOL;
    pub fn OpenClipboard(hWndNewOwner: HWND) -> BOOL;
    pub fn CloseClipboard() -> BOOL;
    pub fn EmptyClipboard() -> BOOL;
    pub fn SetClipboardData(uFormat: UINT, hMem: HANDLE) -> HANDLE;
}

#[link(name = "gdi32")]
extern "system" {
    pub fn GetStockObject(fnObject: c_int) -> HGDIOBJ;
    pub fn CreateSolidBrush(color: u32) -> HBRUSH;
    pub fn CreatePen(iStyle: c_int, cWidth: c_int, color: u32) -> HPEN;
    pub fn CreateFontW(
        cHeight: c_int,
        cWidth: c_int,
        cEscapement: c_int,
        cOrientation: c_int,
        cWeight: c_int,
        bItalic: u32,
        bUnderline: u32,
        bStrikeOut: u32,
        iCharSet: u32,
        iOutPrecision: u32,
        iClipPrecision: u32,
        iQuality: u32,
        iPitchAndFamily: u32,
        pszFaceName: LPCWSTR,
    ) -> HFONT;
    pub fn SetBkMode(hdc: HDC, mode: c_int) -> c_int;
    pub fn SetTextColor(hdc: HDC, color: u32) -> u32;
    pub fn DrawTextW(hdc: HDC, lpchText: LPCWSTR, cchText: c_int, lprc: *mut RECT, format: UINT) -> c_int;
    pub fn FillRect(hdc: HDC, lprc: *const RECT, hbr: HBRUSH) -> c_int;
    pub fn Rectangle(hdc: HDC, left: c_int, top: c_int, right: c_int, bottom: c_int) -> BOOL;
    pub fn RoundRect(
        hdc: HDC,
        left: c_int,
        top: c_int,
        right: c_int,
        bottom: c_int,
        width: c_int,
        height: c_int,
    ) -> BOOL;
    pub fn CreateCompatibleDC(hdc: HDC) -> HDC;
    pub fn CreateCompatibleBitmap(hdc: HDC, cx: c_int, cy: c_int) -> HBITMAP;
    pub fn SelectObject(hdc: HDC, h: HGDIOBJ) -> HGDIOBJ;
    pub fn BitBlt(
        hdcDest: HDC,
        x: c_int,
        y: c_int,
        cx: c_int,
        cy: c_int,
        hdcSrc: HDC,
        x1: c_int,
        y1: c_int,
        rop: u32,
    ) -> BOOL;
    pub fn DeleteObject(ho: HGDIOBJ) -> BOOL;
    pub fn DeleteDC(hdc: HDC) -> BOOL;
    pub fn CreateRoundRectRgn(x1: c_int, y1: c_int, x2: c_int, y2: c_int, w: c_int, h: c_int) -> HRGN;
    pub fn MoveToEx(hdc: HDC, x: c_int, y: c_int, lppt: *mut POINT) -> BOOL;
    pub fn LineTo(hdc: HDC, x: c_int, y: c_int) -> BOOL;
}

#[link(name = "advapi32")]
extern "system" {
    pub fn RegCreateKeyExW(
        hKey: HKEY,
        lpSubKey: LPCWSTR,
        Reserved: UINT,
        lpClass: LPWSTR,
        dwOptions: UINT,
        samDesired: UINT,
        lpSecurityAttributes: *const c_void,
        phkResult: *mut HKEY,
        lpdwDisposition: *mut UINT,
    ) -> LONG;
    pub fn RegOpenKeyExW(hKey: HKEY, lpSubKey: LPCWSTR, ulOptions: UINT, samDesired: UINT, phkResult: *mut HKEY) -> LONG;
    pub fn RegSetValueExW(
        hKey: HKEY,
        lpValueName: LPCWSTR,
        Reserved: UINT,
        dwType: UINT,
        lpData: *const u8,
        cbData: UINT,
    ) -> LONG;
    pub fn RegDeleteTreeW(hKey: HKEY, lpSubKey: LPCWSTR) -> LONG;
    pub fn RegCloseKey(hKey: HKEY) -> LONG;
    pub fn RegQueryValueExW(
        hKey: HKEY,
        lpValueName: LPCWSTR,
        lpReserved: *mut UINT,
        lpType: *mut UINT,
        lpData: *mut u8,
        lpcbData: *mut UINT,
    ) -> LONG;
}

#[link(name = "shell32")]
extern "system" {
    pub fn SHChangeNotify(wEventId: LONG, uFlags: UINT, dwItem1: *const c_void, dwItem2: *const c_void);
}

pub const HKEY_CURRENT_USER: HKEY = 0x8000_0001usize as *mut c_void;

pub const KEY_READ: UINT = 0x20019;
pub const KEY_WRITE: UINT = 0x20006;

pub const REG_SZ: UINT = 1;

pub const CF_UNICODETEXT: UINT = 13;
pub const GMEM_MOVEABLE: UINT = 0x0002;

pub const MB_OK: UINT = 0x0000;
pub const MB_ICONINFORMATION: UINT = 0x0040;
pub const MB_ICONERROR: UINT = 0x0010;
pub const MB_TOPMOST: UINT = 0x40000;

pub const DEFAULT_GUI_FONT: c_int = 17;
pub const COLOR_BTNFACE: usize = 15;

pub const SHCNE_ASSOCCHANGED: LONG = 0x0800_0000;
pub const SHCNF_IDLIST: UINT = 0x0000;
pub const SHCNF_FLUSH: UINT = 0x1000;

/// Строка в UTF-16LE с завершающим нулём.
pub fn to_wide(s: &str) -> Vec<u16> {
    s.encode_utf16().chain(std::iter::once(0)).collect()
}

/// Включить DPI-aware (чтобы окно не было размытым на высоком разрешении).
pub fn set_dpi_aware() {
    // DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2 = (HANDLE)-4
    unsafe {
        let _ = SetProcessDpiAwarenessContext((-4isize) as HANDLE);
    }
}

/// Жив ли ещё процесс с таким PID (для определения «мёртвых» блокировок).
pub fn process_alive(pid: u32) -> bool {
    const PROCESS_QUERY_LIMITED_INFORMATION: u32 = 0x1000;
    const STILL_ACTIVE: u32 = 259;
    unsafe {
        let h = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, 0, pid);
        if h.is_null() {
            return false;
        }
        let mut code: u32 = 0;
        let ok = GetExitCodeProcess(h, &mut code);
        CloseHandle(h);
        ok != 0 && code == STILL_ACTIVE
    }
}

/// Всплывающее окно-сообщение.
pub fn msgbox(text: &str, title: &str, flags: UINT) {
    if std::env::var_os("CRC32MENU_QUIET").is_some() {
        return; // тихий режим для автотестов/скриптов
    }
    let t = to_wide(text);
    let c = to_wide(title);
    unsafe {
        MessageBoxW(std::ptr::null_mut(), t.as_ptr(), c.as_ptr(), flags);
    }
}

pub fn msgbox_info(text: &str) {
    msgbox(text, "CRC32", MB_OK | MB_ICONINFORMATION | MB_TOPMOST);
}

pub fn msgbox_error(text: &str) {
    msgbox(text, "CRC32 — ошибка", MB_OK | MB_ICONERROR | MB_TOPMOST);
}

/// Копирование текста в буфер обмена (с повторами, если он занят).
pub fn copy_to_clipboard(text: &str) -> Result<(), String> {
    let data = to_wide(text);
    let bytes = data.len() * 2;
    for attempt in 0..25u32 {
        unsafe {
            if OpenClipboard(std::ptr::null_mut()) == 0 {
                if attempt < 24 {
                    std::thread::sleep(std::time::Duration::from_millis(80));
                    continue;
                }
                return Err(format!(
                    "Буфер обмена занят другим приложением (ошибка {})",
                    GetLastError()
                ));
            }
            let h = GlobalAlloc(GMEM_MOVEABLE, bytes);
            if h.is_null() {
                let e = GetLastError();
                CloseClipboard();
                return Err(format!("Не удалось выделить память ({e})"));
            }
            let p = GlobalLock(h);
            if p.is_null() {
                let e = GetLastError();
                GlobalFree(h);
                CloseClipboard();
                return Err(format!("Не удалось заблокировать память ({e})"));
            }
            std::ptr::copy_nonoverlapping(data.as_ptr(), p as *mut u16, data.len());
            GlobalUnlock(h);
            EmptyClipboard();
            if SetClipboardData(CF_UNICODETEXT, h).is_null() {
                let e = GetLastError();
                GlobalFree(h);
                CloseClipboard();
                return Err(format!("Не удалось скопировать в буфер обмена ({e})"));
            }
            CloseClipboard();
        }
        return Ok(());
    }
    unreachable!()
}

// ---------- Реестр ----------

pub fn reg_open_key(hive: HKEY, path: &str, access: UINT) -> Result<HKEY, u32> {
    let p = to_wide(path);
    let mut h: HKEY = std::ptr::null_mut();
    let r = unsafe { RegOpenKeyExW(hive, p.as_ptr(), 0, access, &mut h) };
    if r == 0 {
        Ok(h)
    } else {
        Err(r as u32)
    }
}

pub fn reg_create_key(hive: HKEY, path: &str) -> Result<HKEY, u32> {
    let p = to_wide(path);
    let mut h: HKEY = std::ptr::null_mut();
    let mut disp: UINT = 0;
    let r = unsafe {
        RegCreateKeyExW(
            hive,
            p.as_ptr(),
            0,
            std::ptr::null_mut(),
            0,
            KEY_WRITE,
            std::ptr::null(),
            &mut h,
            &mut disp,
        )
    };
    if r == 0 {
        Ok(h)
    } else {
        Err(r as u32)
    }
}

/// Установить строковое значение. name == "" -> значение по умолчанию.
pub fn reg_set_sz(hkey: HKEY, name: &str, value: &str) -> Result<(), u32> {
    let n = to_wide(name);
    let v = to_wide(value);
    let r = unsafe { RegSetValueExW(hkey, n.as_ptr(), 0, REG_SZ, v.as_ptr() as *const u8, (v.len() * 2) as u32) };
    if r == 0 {
        Ok(())
    } else {
        Err(r as u32)
    }
}

pub fn reg_get_sz(hkey: HKEY, name: &str) -> Result<String, u32> {
    let n = to_wide(name);
    let mut need: UINT = 0;
    let r = unsafe { RegQueryValueExW(hkey, n.as_ptr(), std::ptr::null_mut(), std::ptr::null_mut(), std::ptr::null_mut(), &mut need) };
    if r != 0 {
        return Err(r as u32);
    }
    if need == 0 {
        return Ok(String::new());
    }
    let mut buf = vec![0u16; (need as usize / 2) + 1];
    let mut size = need;
    let r2 = unsafe { RegQueryValueExW(hkey, n.as_ptr(), std::ptr::null_mut(), std::ptr::null_mut(), buf.as_mut_ptr() as *mut u8, &mut size) };
    if r2 != 0 {
        return Err(r2 as u32);
    }
    Ok(String::from_utf16_lossy(&buf).trim_end_matches('\0').to_string())
}

pub fn reg_close(hkey: HKEY) {
    unsafe {
        RegCloseKey(hkey);
    }
}

pub fn reg_delete_tree(hive: HKEY, path: &str) -> Result<(), u32> {
    let p = to_wide(path);
    let r = unsafe { RegDeleteTreeW(hive, p.as_ptr()) };
    if r == 0 {
        Ok(())
    } else {
        Err(r as u32)
    }
}

/// Сообщить Explorer, что ассоциации изменились (обновить контекстные меню).
pub fn refresh_shell() {
    unsafe {
        SHChangeNotify(SHCNE_ASSOCCHANGED, SHCNF_IDLIST | SHCNF_FLUSH, std::ptr::null(), std::ptr::null());
    }
}