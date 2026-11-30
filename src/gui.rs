//! Компактный тёмный флайаут в стиле Windows 11:
//! без системного заголовка, со скруглёнными углами, крупным значением CRC-32
//! и собственным выпадающим списком файлов. Вся отрисовка — GDI, без нативных
//! контролов, чтобы вид не зависел от темы системы.

#![allow(non_snake_case, non_upper_case_globals)]

use crate::win::*;
use std::os::raw::c_int;
use std::sync::OnceLock;

/// Одна строка списка: контрольная сумма + путь.
#[derive(Clone)]
pub struct GuiItem {
    pub crc: String,
    pub path: String,
}

// --- Логические размеры (умножаются на DPI) ---
const W_LOG: i32 = 430;
const BASE_H_LOG: i32 = 112;
const LIST_TOP_LOG: i32 = 104;
const ROW_H_LOG: i32 = 26;
const MAX_ROWS: usize = 6;
const PAD_LOG: i32 = 16;
const RADIUS_LOG: i32 = 12;

// --- Стили окна ---
const WS_POPUP: u32 = 0x8000_0000;
const WS_VISIBLE: u32 = 0x1000_0000;
const WS_EX_TOOLWINDOW: u32 = 0x0000_0080;
const CS_DROPSHADOW: u32 = 0x0002_0000;
const CS_HREDRAW: u32 = 0x0000_0002;
const CS_VREDRAW: u32 = 0x0000_0001;

// --- Сообщения ---
const WM_CREATE: u32 = 0x0001;
const WM_DESTROY: u32 = 0x0002;
const WM_PAINT: u32 = 0x000F;
const WM_CLOSE: u32 = 0x0010;
const WM_ERASEBKGND: u32 = 0x0014;
const WM_KEYDOWN: u32 = 0x0100;
const WM_TIMER: u32 = 0x0113;
const WM_MOUSEMOVE: u32 = 0x0200;
const WM_LBUTTONDOWN: u32 = 0x0201;
const WM_LBUTTONUP: u32 = 0x0202;
const WM_MOUSELEAVE: u32 = 0x02A3;
const WM_EXITSIZEMOVE: u32 = 0x0232;
const WM_NCLBUTTONDOWN: u32 = 0x00A1;

// --- Прочее ---
const GWLP_USERDATA: c_int = -21;
const IDC_ARROW: usize = 32512;
const IDC_HAND: usize = 32649;
const SWP_NOZORDER: u32 = 0x0004;
const SWP_NOACTIVATE: u32 = 0x0010;
const SWP_SHOWWINDOW: u32 = 0x0040;
const SW_SHOWNORMAL: c_int = 1;
const HWND_TOPMOST: isize = -1;
const HWND_NOTOPMOST: isize = -2;
const SWP_NOSIZE: u32 = 0x0001;
const SWP_NOMOVE: u32 = 0x0002;
const HTCAPTION: usize = 2;

const DT_LEFT: u32 = 0x0000;
const DT_VCENTER: u32 = 0x0004;
const DT_SINGLELINE: u32 = 0x0020;
const DT_NOPREFIX: u32 = 0x0800;
const DT_END_ELLIPSIS: u32 = 0x8000;

const NULL_PEN: c_int = 8;
const NULL_BRUSH: c_int = 5;
const SRCCOPY: u32 = 0x00CC_0020;
const TME_LEAVE: u32 = 0x0002;

// --- Состояния наведения ---
const HOVER_NONE: i32 = -1;
const HOVER_CLOSE: i32 = 0;
const HOVER_COPY: i32 = 1;
const HOVER_TOGGLE: i32 = 2;
const HOVER_ROW_BASE: i32 = 100;

const fn rgb(r: u32, g: u32, b: u32) -> u32 {
    r | (g << 8) | (b << 16)
}

// Палитра флайаута
const C_BG: u32 = rgb(32, 32, 32);
const C_TEXT: u32 = rgb(245, 245, 245);
const C_MUTED: u32 = rgb(150, 150, 150);
const C_BTN: u32 = rgb(47, 47, 47);
const C_BTN_HOVER: u32 = rgb(64, 64, 64);
const C_ACCENT: u32 = rgb(76, 194, 255);
const C_ERROR: u32 = rgb(255, 138, 138);
const C_SEPARATOR: u32 = rgb(48, 48, 48);
const C_ROW_HOVER: u32 = rgb(54, 54, 54);
const C_ROW_TEXT: u32 = rgb(190, 190, 190);

struct Fonts {
    small: HFONT,
    value: HFONT,
    button: HFONT,
}

struct GuiData {
    items: Vec<GuiItem>,
    current: usize,
    hover: i32,
    expanded: bool,
    scale: f32,
    fonts: Fonts,
    flash: bool,
    error: Option<String>,
    anchor_y: i32,
}

static PENDING_ITEMS: OnceLock<Vec<GuiItem>> = OnceLock::new();
static CLASS_REGISTERED: OnceLock<()> = OnceLock::new();
static CLASS_NAME: OnceLock<Vec<u16>> = OnceLock::new();

fn sc(v: i32, s: f32) -> i32 {
    (v as f32 * s).round() as i32
}

fn rect(l: i32, t: i32, r: i32, b: i32, s: f32) -> RECT {
    RECT {
        left: sc(l, s),
        top: sc(t, s),
        right: sc(r, s),
        bottom: sc(b, s),
    }
}

fn close_rect(s: f32) -> RECT {
    rect(W_LOG - PAD_LOG - 26, 8, W_LOG - PAD_LOG, 34, s)
}
fn copy_rect(s: f32) -> RECT {
    rect(W_LOG - PAD_LOG - 160, 36, W_LOG - PAD_LOG, 72, s)
}
fn value_rect(s: f32) -> RECT {
    rect(PAD_LOG, 32, W_LOG - PAD_LOG - 170, 74, s)
}
fn path_rect(s: f32) -> RECT {
    rect(PAD_LOG, 78, W_LOG - PAD_LOG - 22, 96, s)
}
fn chev_rect(s: f32) -> RECT {
    rect(W_LOG - PAD_LOG - 18, 76, W_LOG - PAD_LOG, 98, s)
}
fn row_rect(i: i32, s: f32) -> RECT {
    let top = LIST_TOP_LOG + i * ROW_H_LOG;
    rect(8, top, W_LOG - 8, top + ROW_H_LOG - 2, s)
}

fn in_rect(r: &RECT, x: i32, y: i32) -> bool {
    x >= r.left && x < r.right && y >= r.top && y < r.bottom
}

/// Показать окно и заблокировать поток до его закрытия.
pub fn run_gui(items: Vec<GuiItem>) -> i32 {
    if items.is_empty() {
        return 1;
    }

    // Диагностика/автотесты: сохранить содержимое окна в файл.
    if let Ok(path) = std::env::var("CRC32MENU_DUMP") {
        let text = items
            .iter()
            .map(|it| format!("{}\t{}", it.crc, it.path))
            .collect::<Vec<_>>()
            .join("\r\n");
        let _ = std::fs::write(path, text);
    }

    let _ = PENDING_ITEMS.set(items);

    unsafe {
        let hi = GetModuleHandleW(std::ptr::null());
        let class_name = CLASS_NAME.get_or_init(|| to_wide("Crc32MenuWndCls"));

        CLASS_REGISTERED.get_or_init(|| {
            let wc = WNDCLASSW {
                style: CS_HREDRAW | CS_VREDRAW | CS_DROPSHADOW,
                lpfnWndProc: wnd_proc,
                cbClsExtra: 0,
                cbWndExtra: 0,
                hInstance: hi,
                hIcon: std::ptr::null_mut(),
                hCursor: LoadCursorW(std::ptr::null_mut(), IDC_ARROW as *const u16),
                hbrBackground: std::ptr::null_mut(), // фон рисуем сами
                lpszMenuName: std::ptr::null(),
                lpszClassName: class_name.as_ptr(),
            };
            RegisterClassW(&wc);
        });

        let hwnd = CreateWindowExW(
            WS_EX_TOOLWINDOW,
            class_name.as_ptr(),
            to_wide("CRC32").as_ptr(),
            WS_POPUP | WS_VISIBLE,
            100,
            100,
            sc(W_LOG, 1.0),
            sc(BASE_H_LOG, 1.0),
            std::ptr::null_mut(),
            std::ptr::null_mut(),
            hi,
            std::ptr::null_mut(),
        );
        if hwnd.is_null() {
            return 2;
        }

        // Размер/положение с учётом DPI, по центру экрана.
        let s = (GetDpiForWindow(hwnd).max(96) as f32) / 96.0;
        let w = sc(W_LOG, s);
        let h = sc(BASE_H_LOG, s);
        let cx = GetSystemMetrics(0);
        let cy = GetSystemMetrics(1);
        let x = ((cx - w) / 2).max(0);
        let y = ((cy - h) / 2).max(0);
        if let Some(d) = data_mut(hwnd) {
            d.scale = s;
            d.anchor_y = y;
        }
        SetWindowPos(hwnd, std::ptr::null_mut(), x, y, w, h, SWP_NOZORDER | SWP_NOACTIVATE);
        apply_region(hwnd);

        // Режим автоматической проверки (для тестов): окно само закроется.
        if std::env::var("CRC32MENU_SMOKE").is_ok() {
            SetTimer(hwnd, 1, 1200, std::ptr::null());
        }

        // Показываем и активируем (Проводник мог перекрыть окно).
        ShowWindow(hwnd, SW_SHOWNORMAL);
        SetWindowPos(
            hwnd,
            HWND_TOPMOST as HWND,
            0,
            0,
            0,
            0,
            SWP_NOMOVE | SWP_NOSIZE | SWP_SHOWWINDOW,
        );

        let fg = GetForegroundWindow();
        let fg_thread = GetWindowThreadProcessId(fg, std::ptr::null_mut());
        let my_thread = GetCurrentThreadId();
        let attached = fg_thread != 0 && fg_thread != my_thread;
        if attached {
            AttachThreadInput(my_thread, fg_thread, 1);
        }
        SetForegroundWindow(hwnd);
        if attached {
            AttachThreadInput(my_thread, fg_thread, 0);
        }
        SetFocus(hwnd);

        SetWindowPos(
            hwnd,
            HWND_NOTOPMOST as HWND,
            0,
            0,
            0,
            0,
            SWP_NOMOVE | SWP_NOSIZE | SWP_SHOWWINDOW,
        );

        let mut msg: MSG = std::mem::zeroed();
        while GetMessageW(&mut msg, std::ptr::null_mut(), 0, 0) > 0 {
            TranslateMessage(&msg);
            DispatchMessageW(&msg);
        }
    }
    0
}

unsafe fn data_ptr(hwnd: HWND) -> *mut GuiData {
    GetWindowLongPtrW(hwnd, GWLP_USERDATA) as *mut GuiData
}

unsafe fn data_mut(hwnd: HWND) -> Option<&'static mut GuiData> {
    let p = data_ptr(hwnd);
    if p.is_null() {
        None
    } else {
        Some(&mut *p)
    }
}

unsafe fn data_ref(hwnd: HWND) -> Option<&'static GuiData> {
    let p = data_ptr(hwnd);
    if p.is_null() {
        None
    } else {
        Some(&*p)
    }
}

unsafe extern "system" fn wnd_proc(hwnd: HWND, msg: UINT, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
    match msg {
        WM_CREATE => on_create(hwnd),
        WM_PAINT => {
            on_paint(hwnd);
            0
        }
        WM_ERASEBKGND => 1,
        WM_MOUSEMOVE => {
            let x = (lparam as u32 & 0xFFFF) as i16 as i32;
            let y = ((lparam as u32 >> 16) & 0xFFFF) as i16 as i32;
            on_mouse_move(hwnd, x, y);
            0
        }
        WM_MOUSELEAVE => {
            if let Some(d) = data_mut(hwnd) {
                if d.hover != HOVER_NONE {
                    d.hover = HOVER_NONE;
                    InvalidateRect(hwnd, std::ptr::null(), 0);
                }
            }
            0
        }
        WM_LBUTTONDOWN => {
            let x = (lparam as u32 & 0xFFFF) as i16 as i32;
            let y = ((lparam as u32 >> 16) & 0xFFFF) as i16 as i32;
            on_lbutton_down(hwnd, x, y);
            0
        }
        WM_LBUTTONUP => {
            let x = (lparam as u32 & 0xFFFF) as i16 as i32;
            let y = ((lparam as u32 >> 16) & 0xFFFF) as i16 as i32;
            on_lbutton_up(hwnd, x, y);
            0
        }
        WM_KEYDOWN => {
            on_key(hwnd, wparam);
            0
        }
        WM_TIMER => {
            match wparam {
                1 => {
                    DestroyWindow(hwnd);
                }
                2 => {
                    KillTimer(hwnd, 2);
                    if let Some(d) = data_mut(hwnd) {
                        d.flash = false;
                    }
                    InvalidateRect(hwnd, std::ptr::null(), 0);
                }
                3 => {
                    KillTimer(hwnd, 3);
                    if let Some(d) = data_mut(hwnd) {
                        d.error = None;
                    }
                    InvalidateRect(hwnd, std::ptr::null(), 0);
                }
                _ => {}
            }
            0
        }
        WM_EXITSIZEMOVE => {
            if let Some(d) = data_mut(hwnd) {
                let mut r: RECT = std::mem::zeroed();
                GetWindowRect(hwnd, &mut r);
                d.anchor_y = r.top;
            }
            0
        }
        WM_CLOSE => {
            DestroyWindow(hwnd);
            0
        }
        WM_DESTROY => {
            let p = data_ptr(hwnd);
            if !p.is_null() {
                let d = Box::from_raw(p);
                DeleteObject(d.fonts.small);
                DeleteObject(d.fonts.value);
                DeleteObject(d.fonts.button);
                drop(d);
            }
            PostQuitMessage(0);
            0
        }
        _ => DefWindowProcW(hwnd, msg, wparam, lparam),
    }
}

unsafe fn on_create(hwnd: HWND) -> LRESULT {
    let s = (GetDpiForWindow(hwnd).max(96) as f32) / 96.0;
    let dpi = (GetDpiForWindow(hwnd).max(96)) as i32;
    let fonts = Fonts {
        small: create_font(9, 400, "Segoe UI", dpi),
        value: create_font(20, 600, "Segoe UI", dpi),
        button: create_font(9, 400, "Segoe UI", dpi),
    };
    let items = PENDING_ITEMS.get().cloned().unwrap_or_default();
    let data = Box::new(GuiData {
        items,
        current: 0,
        hover: HOVER_NONE,
        expanded: false,
        scale: s,
        fonts,
        flash: false,
        error: None,
        anchor_y: 100,
    });
    SetWindowLongPtrW(hwnd, GWLP_USERDATA, Box::into_raw(data) as isize);

    // Автокопирование первой суммы сразу при открытии.
    do_copy(hwnd);
    0
}

unsafe fn create_font(pt: i32, weight: i32, face: &str, dpi: i32) -> HFONT {
    let h = -((pt * dpi) / 72);
    let face = to_wide(face);
    CreateFontW(
        h,
        0,
        0,
        0,
        weight,
        0,
        0,
        0,
        1, // DEFAULT_CHARSET
        0, // OUT_DEFAULT_PRECIS
        0, // CLIP_DEFAULT_PRECIS
        5, // CLEARTYPE_QUALITY
        0, // DEFAULT_PITCH | FF_DONTCARE
        face.as_ptr(),
    )
}

unsafe fn apply_region(hwnd: HWND) {
    let mut rc: RECT = std::mem::zeroed();
    GetClientRect(hwnd, &mut rc);
    let s = data_ref(hwnd).map(|d| d.scale).unwrap_or(1.0);
    let r = sc(RADIUS_LOG, s);
    let hrgn = CreateRoundRectRgn(0, 0, rc.right + 1, rc.bottom + 1, r * 2, r * 2);
    SetWindowRgn(hwnd, hrgn, 1);
}

unsafe fn do_copy(hwnd: HWND) {
    let crc = {
        let Some(d) = data_ref(hwnd) else { return };
        match d.items.get(d.current) {
            Some(it) => it.crc.clone(),
            None => return,
        }
    };
    let result = copy_to_clipboard(&crc);
    if let Some(d) = data_mut(hwnd) {
        match result {
            Ok(()) => {
                d.flash = true;
                d.error = None;
                SetTimer(hwnd, 2, 1300, std::ptr::null());
            }
            Err(e) => {
                d.flash = false;
                d.error = Some(e);
                SetTimer(hwnd, 3, 4000, std::ptr::null());
            }
        }
    }
    InvalidateRect(hwnd, std::ptr::null(), 0);
}

fn visible_rows(d: &GuiData) -> (usize, usize) {
    let start = if d.current >= MAX_ROWS {
        d.current + 1 - MAX_ROWS
    } else {
        0
    };
    let end = (start + MAX_ROWS).min(d.items.len());
    (start, end)
}

fn logical_height(d: &GuiData) -> i32 {
    if d.expanded {
        let (start, end) = visible_rows(d);
        LIST_TOP_LOG + ((end - start) as i32) * ROW_H_LOG + 8
    } else {
        BASE_H_LOG
    }
}

unsafe fn relayout(hwnd: HWND) {
    let (w, h) = {
        let Some(d) = data_ref(hwnd) else { return };
        (sc(W_LOG, d.scale), sc(logical_height(d), d.scale))
    };
    let mut wr: RECT = std::mem::zeroed();
    GetWindowRect(hwnd, &mut wr);
    let screen_h = GetSystemMetrics(1);
    let mut y = data_ref(hwnd).map(|d| d.anchor_y).unwrap_or(wr.top);
    if y + h > screen_h - 8 {
        y = (screen_h - h - 8).max(8);
    }
    SetWindowPos(
        hwnd,
        std::ptr::null_mut(),
        wr.left,
        y,
        w,
        h,
        SWP_NOZORDER | SWP_NOACTIVATE,
    );
    apply_region(hwnd);
    InvalidateRect(hwnd, std::ptr::null(), 0);
}

unsafe fn toggle_list(hwnd: HWND) {
    let mut changed = false;
    if let Some(d) = data_mut(hwnd) {
        if d.items.len() > 1 {
            d.expanded = !d.expanded;
            changed = true;
        }
    }
    if changed {
        relayout(hwnd);
    }
}

unsafe fn hit_test(hwnd: HWND, x: i32, y: i32) -> i32 {
    let Some(d) = data_ref(hwnd) else {
        return HOVER_NONE;
    };
    let s = d.scale;
    if in_rect(&close_rect(s), x, y) {
        return HOVER_CLOSE;
    }
    if in_rect(&copy_rect(s), x, y) {
        return HOVER_COPY;
    }
    if d.expanded {
        let (start, end) = visible_rows(d);
        for vis in 0..(end - start) {
            if in_rect(&row_rect(vis as i32, s), x, y) {
                return HOVER_ROW_BASE + vis as i32;
            }
        }
    }
    if d.items.len() > 1 && (in_rect(&chev_rect(s), x, y) || in_rect(&path_rect(s), x, y)) {
        return HOVER_TOGGLE;
    }
    HOVER_NONE
}

unsafe fn on_mouse_move(hwnd: HWND, x: i32, y: i32) {
    let h = hit_test(hwnd, x, y);
    let changed = {
        match data_mut(hwnd) {
            Some(d) => {
                let ch = d.hover != h;
                d.hover = h;
                ch
            }
            None => false,
        }
    };
    if changed {
        InvalidateRect(hwnd, std::ptr::null(), 0);
    }
    let cur = if h != HOVER_NONE { IDC_HAND } else { IDC_ARROW };
    SetCursor(LoadCursorW(std::ptr::null_mut(), cur as *const u16));

    let mut tme = TRACKMOUSEEVENT {
        cbSize: std::mem::size_of::<TRACKMOUSEEVENT>() as u32,
        dwFlags: TME_LEAVE,
        hwndTrack: hwnd,
        dwHoverTime: 0,
    };
    TrackMouseEvent(&mut tme);
}

unsafe fn on_lbutton_down(hwnd: HWND, x: i32, y: i32) {
    let hit = hit_test(hwnd, x, y);
    let s = data_ref(hwnd).map(|d| d.scale).unwrap_or(1.0);
    if hit == HOVER_NONE && y < sc(76, s) {
        ReleaseCapture();
        SendMessageW(hwnd, WM_NCLBUTTONDOWN, HTCAPTION, 0);
    }
}

unsafe fn on_lbutton_up(hwnd: HWND, x: i32, y: i32) {
    let hit = hit_test(hwnd, x, y);
    match hit {
        HOVER_CLOSE => {
            DestroyWindow(hwnd);
        }
        HOVER_COPY => do_copy(hwnd),
        HOVER_TOGGLE => toggle_list(hwnd),
        h if h >= HOVER_ROW_BASE => {
            let vis = (h - HOVER_ROW_BASE) as usize;
            if let Some(d) = data_mut(hwnd) {
                let (start, _) = visible_rows(d);
                let idx = start + vis;
                if idx < d.items.len() {
                    d.current = idx;
                    d.expanded = false;
                }
            }
            relayout(hwnd);
            do_copy(hwnd);
        }
        _ => {}
    }
}

unsafe fn on_key(hwnd: HWND, vk: usize) {
    match vk {
        0x1B => {
            // Esc
            DestroyWindow(hwnd);
        }
        0x26 | 0x28 => {
            // Up / Down
            let mut moved = false;
            if let Some(d) = data_mut(hwnd) {
                if d.items.len() > 1 {
                    if vk == 0x26 {
                        d.current = if d.current == 0 { d.items.len() - 1 } else { d.current - 1 };
                    } else {
                        d.current = (d.current + 1) % d.items.len();
                    }
                    moved = true;
                }
            }
            if moved {
                relayout(hwnd);
                do_copy(hwnd);
            }
        }
        0x0D => do_copy(hwnd), // Enter
        0x43 => {
            // C
            if GetKeyState(0x11) as u16 & 0x8000 != 0 {
                do_copy(hwnd);
            }
        }
        _ => {}
    }
}

// ---------- Отрисовка ----------

unsafe fn on_paint(hwnd: HWND) {
    let mut ps: PAINTSTRUCT = std::mem::zeroed();
    let hdc = BeginPaint(hwnd, &mut ps);
    let mut rc: RECT = std::mem::zeroed();
    GetClientRect(hwnd, &mut rc);
    if rc.right <= 0 || rc.bottom <= 0 {
        EndPaint(hwnd, &ps);
        return;
    }

    let mem = CreateCompatibleDC(hdc);
    let bmp = CreateCompatibleBitmap(hdc, rc.right, rc.bottom);
    let old_bmp = SelectObject(mem, bmp);

    let bg = CreateSolidBrush(C_BG);
    FillRect(mem, &rc, bg);
    DeleteObject(bg);

    if let Some(d) = data_ref(hwnd) {
        let s = d.scale;
        SetBkMode(mem, 1); // TRANSPARENT

        // Подпись
        SelectObject(mem, d.fonts.small);
        SetTextColor(mem, C_MUTED);
        let mut cap = rect(PAD_LOG, 10, W_LOG - PAD_LOG, 28, s);
        draw_text(mem, "CRC32", &mut cap, DT_LEFT | DT_VCENTER | DT_SINGLELINE | DT_NOPREFIX);

        // Кнопка закрытия
        let cr = close_rect(s);
        if d.hover == HOVER_CLOSE {
            fill_round(mem, &cr, sc(8, s), C_BTN_HOVER);
        }
        let x_col = if d.hover == HOVER_CLOSE {
            C_TEXT
        } else {
            rgb(200, 200, 200)
        };
        draw_x(mem, &cr, x_col, s);

        // Крупное значение
        if let Some(it) = d.items.get(d.current) {
            SelectObject(mem, d.fonts.value);
            SetTextColor(mem, C_TEXT);
            let mut vr = value_rect(s);
            draw_text(
                mem,
                &it.crc,
                &mut vr,
                DT_LEFT | DT_VCENTER | DT_SINGLELINE | DT_END_ELLIPSIS | DT_NOPREFIX,
            );
        }

        // Кнопка «Копировать»
        let br = copy_rect(s);
        let btn_bg = if d.hover == HOVER_COPY {
            C_BTN_HOVER
        } else {
            C_BTN
        };
        fill_round(mem, &br, sc(8, s), btn_bg);
        draw_copy_icon(mem, &br, s);
        SelectObject(mem, d.fonts.button);
        SetTextColor(mem, if d.flash { C_ACCENT } else { C_TEXT });
        let mut tr = br;
        tr.left += sc(34, s);
        let label = if d.flash { "Скопировано" } else { "Копировать" };
        draw_text(mem, label, &mut tr, DT_LEFT | DT_VCENTER | DT_SINGLELINE | DT_NOPREFIX);

        // Путь или ошибка
        let mut pr = path_rect(s);
        SelectObject(mem, d.fonts.small);
        if let Some(err) = &d.error {
            SetTextColor(mem, C_ERROR);
            draw_text(
                mem,
                err,
                &mut pr,
                DT_LEFT | DT_VCENTER | DT_SINGLELINE | DT_END_ELLIPSIS | DT_NOPREFIX,
            );
        } else if let Some(it) = d.items.get(d.current) {
            SetTextColor(mem, C_MUTED);
            draw_text(
                mem,
                &it.path,
                &mut pr,
                DT_LEFT | DT_VCENTER | DT_SINGLELINE | DT_END_ELLIPSIS | DT_NOPREFIX,
            );
        }

        // Шеврон списка
        if d.items.len() > 1 {
            let ch = chev_rect(s);
            let col = if d.hover == HOVER_TOGGLE { C_ACCENT } else { C_MUTED };
            draw_chevron(mem, &ch, d.expanded, col, s);
        }

        // Раскрытый список
        if d.expanded {
            let sep = rect(0, LIST_TOP_LOG - 5, W_LOG, LIST_TOP_LOG - 4, s);
            let b = CreateSolidBrush(C_SEPARATOR);
            FillRect(mem, &sep, b);
            DeleteObject(b);

            let (start, end) = visible_rows(d);
            for (vis, idx) in (start..end).enumerate() {
                let rr = row_rect(vis as i32, s);
                if d.hover == HOVER_ROW_BASE + vis as i32 {
                    fill_round(mem, &rr, sc(6, s), C_ROW_HOVER);
                }
                if idx == d.current {
                    let bar = RECT {
                        left: rr.left + sc(2, s),
                        top: rr.top + sc(5, s),
                        right: rr.left + sc(5, s),
                        bottom: rr.bottom - sc(5, s),
                    };
                    let b = CreateSolidBrush(C_ACCENT);
                    FillRect(mem, &bar, b);
                    DeleteObject(b);
                }
                SelectObject(mem, d.fonts.small);
                SetTextColor(mem, if idx == d.current { C_TEXT } else { C_ROW_TEXT });
                let it = &d.items[idx];
                let mut tr = rr;
                tr.left += sc(14, s);
                tr.right -= sc(8, s);
                let text = format!("{}   {}", it.crc, it.path);
                draw_text(
                    mem,
                    &text,
                    &mut tr,
                    DT_LEFT | DT_VCENTER | DT_SINGLELINE | DT_END_ELLIPSIS | DT_NOPREFIX,
                );
            }
        }
    }

    BitBlt(hdc, 0, 0, rc.right, rc.bottom, mem, 0, 0, SRCCOPY);
    SelectObject(mem, old_bmp);
    DeleteObject(bmp);
    DeleteDC(mem);
    EndPaint(hwnd, &ps);
}

unsafe fn draw_text(dc: HDC, text: &str, r: &mut RECT, flags: u32) {
    let w = to_wide(text);
    DrawTextW(dc, w.as_ptr(), -1, r, flags);
}

unsafe fn fill_round(dc: HDC, r: &RECT, radius: i32, color: u32) {
    let b = CreateSolidBrush(color);
    let old_b = SelectObject(dc, b);
    let old_p = SelectObject(dc, GetStockObject(NULL_PEN));
    RoundRect(dc, r.left, r.top, r.right, r.bottom, radius * 2, radius * 2);
    SelectObject(dc, old_p);
    SelectObject(dc, old_b);
    DeleteObject(b);
}

unsafe fn draw_x(dc: HDC, r: &RECT, color: u32, s: f32) {
    let cx = (r.left + r.right) / 2;
    let cy = (r.top + r.bottom) / 2;
    let d = sc(5, s);
    let pen = CreatePen(0, sc(2, s).max(1), color);
    let old_p = SelectObject(dc, pen);
    MoveToEx(dc, cx - d, cy - d, std::ptr::null_mut());
    LineTo(dc, cx + d, cy + d);
    MoveToEx(dc, cx - d, cy + d, std::ptr::null_mut());
    LineTo(dc, cx + d, cy - d);
    SelectObject(dc, old_p);
    DeleteObject(pen);
}

unsafe fn draw_chevron(dc: HDC, r: &RECT, up: bool, color: u32, s: f32) {
    let cx = (r.left + r.right) / 2;
    let cy = (r.top + r.bottom) / 2;
    let w = sc(5, s);
    let h = sc(3, s);
    let pen = CreatePen(0, sc(2, s).max(1), color);
    let old_p = SelectObject(dc, pen);
    if up {
        MoveToEx(dc, cx - w, cy + h, std::ptr::null_mut());
        LineTo(dc, cx, cy - h);
        LineTo(dc, cx + w, cy + h);
    } else {
        MoveToEx(dc, cx - w, cy - h, std::ptr::null_mut());
        LineTo(dc, cx, cy + h);
        LineTo(dc, cx + w, cy - h);
    }
    SelectObject(dc, old_p);
    DeleteObject(pen);
}

unsafe fn draw_copy_icon(dc: HDC, r: &RECT, s: f32) {
    let pen = CreatePen(0, sc(1, s).max(1), rgb(210, 210, 210));
    let old_p = SelectObject(dc, pen);
    let old_b = SelectObject(dc, GetStockObject(NULL_BRUSH));
    let x = r.left + sc(14, s);
    let y = (r.top + r.bottom) / 2 - sc(6, s);
    Rectangle(dc, x, y + sc(3, s), x + sc(9, s), y + sc(13, s));
    Rectangle(dc, x + sc(3, s), y, x + sc(12, s), y + sc(10, s));
    SelectObject(dc, old_b);
    SelectObject(dc, old_p);
    DeleteObject(pen);
}