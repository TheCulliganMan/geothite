//! Standalone Windows launcher for the local Minnesota 3D location viewer.
//! Compile with rustc --edition=2024 and the desktop build's windows-sys 0.52
//! (Gdi, Controls, HiDpi, KeyboardAndMouse, WindowsAndMessaging, LibraryLoader).
//! The only runtime dependencies are the packaged studio and its own assets.

#![windows_subsystem = "windows"]

use std::cell::{Cell, RefCell};
use std::env;
use std::io;
use std::os::windows::process::CommandExt;
use std::path::PathBuf;
use std::process::{Child, Command, ExitCode};
use std::ptr;

use windows_sys::Win32::Foundation::{HWND, LPARAM, LRESULT, POINT, RECT, WPARAM};
use windows_sys::Win32::Graphics::Gdi as gdi;
use windows_sys::Win32::System::LibraryLoader;
use windows_sys::Win32::System::Threading::CREATE_NO_WINDOW;
use windows_sys::Win32::UI::Controls::{DRAWITEMSTRUCT, ODS_FOCUS, ODS_SELECTED};
use windows_sys::Win32::UI::HiDpi;
use windows_sys::Win32::UI::Input::KeyboardAndMouse as keys;
use windows_sys::Win32::UI::WindowsAndMessaging as win;

#[path = "minnesota_tour/stops.rs"]
mod stops;
use stops::{STOPS, Stop, TIMES};
const WIDTH: i32 = 828;
const HEIGHT: i32 = 576;
const PAPER: u32 = 0xfff3d6;
const TEAL: u32 = 0x7ce1ca;
const SOFT: u32 = 0xa6c4c7;
const DEEP: u32 = 0x081b26;

thread_local! {
    static SCALE: Cell<f32> = const { Cell::new(1.) };
    static TIME: Cell<usize> = const { Cell::new(1) };
    static HOVER: Cell<HWND> = const { Cell::new(0) };
    static PLAYER: RefCell<Option<Child>> = const { RefCell::new(None) };
}

fn bundle() -> io::Result<PathBuf> {
    let mut dir = env::current_exe()?;
    dir.pop();
    for name in ["Studio.exe", "core-modular.crystalpack"] {
        let path = dir.join(name);
        if !path.is_file() || path.metadata()?.len() == 0 {
            return Err(io::Error::new(
                io::ErrorKind::NotFound,
                format!(
                    "Place {name} beside the tour launcher in {}.",
                    dir.display()
                ),
            ));
        }
    }
    Ok(dir)
}

fn launch(stop: &Stop) -> io::Result<Child> {
    let dir = bundle()?;
    // --live belongs to the paired screenshot exporter. Omitting both options
    // leaves the 3D window open and supplies no save path to the renderer.
    Command::new(dir.join("Studio.exe"))
        .current_dir(&dir)
        .arg("--pack")
        .arg(dir.join("core-modular.crystalpack"))
        .args(stops::arguments(stop, TIMES[TIME.get()].1))
        .env_remove("CRYSTAL_RENDER_TEST_CAPTURE_TARGET")
        .env_remove("CRYSTAL_RENDER_TEST_SECOND_VIEW")
        .creation_flags(CREATE_NO_WINDOW)
        .spawn()
}

fn wide(text: &str) -> Vec<u16> {
    text.encode_utf16().chain([0]).collect()
}

fn notice(window: HWND, message: &str) {
    // SAFETY: Both null-terminated buffers live through the synchronous call.
    unsafe {
        win::MessageBoxW(
            window,
            wide(message).as_ptr(),
            wide("Minnesota  /  3D Tour").as_ptr(),
            win::MB_ICONERROR,
        );
    }
}

fn px(value: i32) -> i32 {
    (value as f32 * SCALE.get()).round() as i32
}
fn color(rgb: u32) -> u32 {
    (rgb & 0xff) << 16 | (rgb & 0xff00) | (rgb >> 16)
}
fn rect(x: i32, y: i32, w: i32, h: i32) -> RECT {
    RECT {
        left: px(x),
        top: px(y),
        right: px(x + w),
        bottom: px(y + h),
    }
}

// A borrowed DC belongs to the current WM_PAINT or WM_DRAWITEM. Restore its
// state before returning control to Windows, including the stock pen/brush.
struct Canvas(gdi::HDC, i32);
impl Canvas {
    fn new(dc: gdi::HDC) -> Self {
        // SAFETY: dc is a valid DC supplied by Windows for the current paint.
        unsafe {
            let saved = gdi::SaveDC(dc);
            gdi::SelectObject(dc, gdi::GetStockObject(gdi::DC_BRUSH));
            gdi::SelectObject(dc, gdi::GetStockObject(gdi::NULL_PEN));
            gdi::SetBkMode(dc, gdi::TRANSPARENT as i32);
            Self(dc, saved)
        }
    }
    fn fill(&self, r: RECT, rgb: u32) {
        // SAFETY: GDI borrows the DC and reads the supplied rectangle in this call.
        unsafe {
            gdi::SetDCBrushColor(self.0, color(rgb));
            gdi::FillRect(self.0, &r, gdi::GetStockObject(gdi::DC_BRUSH));
        }
    }
    fn shape(&self, vertices: &[(i32, i32)], rgb: u32) {
        let points: Vec<_> = vertices
            .iter()
            .map(|&(x, y)| POINT { x: px(x), y: px(y) })
            .collect();
        // SAFETY: Polygon reads exactly the initialized contiguous points.
        unsafe {
            gdi::SetDCBrushColor(self.0, color(rgb));
            gdi::Polygon(self.0, points.as_ptr(), points.len() as i32);
        }
    }
    fn text(&self, r: RECT, label: &str, size: i32, bold: bool, rgb: u32, center: bool) {
        let mut bounds = r;
        let flags = gdi::DT_SINGLELINE
            | gdi::DT_VCENTER
            | gdi::DT_NOPREFIX
            | gdi::DT_END_ELLIPSIS
            | if center { gdi::DT_CENTER } else { gdi::DT_LEFT };
        // SAFETY: Both strings stay live through their calls. The font is
        // deselected before deletion, restoring the previous DC font.
        unsafe {
            let font = gdi::CreateFontW(
                -px(size),
                0,
                0,
                0,
                if bold { 600 } else { 400 },
                0,
                0,
                0,
                1,
                0,
                0,
                5,
                0,
                wide("Segoe UI").as_ptr(),
            );
            let old = gdi::SelectObject(self.0, font);
            gdi::SetTextColor(self.0, color(rgb));
            gdi::DrawTextW(self.0, wide(label).as_ptr(), -1, &mut bounds, flags);
            gdi::SelectObject(self.0, old);
            gdi::DeleteObject(font);
        }
    }
    fn scenery(&self) {
        self.fill(rect(0, 0, WIDTH, HEIGHT), DEEP);
        self.fill(rect(0, 0, WIDTH, 146), 0x102e43);
        for (x, y, r) in [
            (317, 29, 3),
            (402, 17, 2),
            (470, 42, 4),
            (535, 25, 2),
            (685, 38, 2),
            (745, 17, 3),
            (372, 51, 1),
            (553, 48, 1),
        ] {
            self.fill(rect(x - r, y, r * 2 + 1, 1), PAPER);
            self.fill(rect(x, y - r, 1, r * 2 + 1), PAPER);
        }
        // SAFETY: Canvas owns the current DC state, including its stock brush.
        unsafe {
            gdi::SetDCBrushColor(self.0, color(0xffc47c));
            gdi::Ellipse(self.0, px(572), px(22), px(654), px(104));
        }
        self.shape(
            &[
                (302, 100),
                (376, 73),
                (406, 79),
                (481, 55),
                (560, 76),
                (610, 85),
                (704, 50),
                (828, 87),
                (828, 111),
                (302, 111),
            ],
            0x31576a,
        );
        self.shape(
            &[
                (268, 110),
                (367, 87),
                (449, 97),
                (533, 77),
                (604, 95),
                (696, 68),
                (777, 67),
                (828, 88),
                (828, 117),
                (268, 117),
            ],
            0x237171,
        );
        self.fill(rect(270, 106, 558, 40), 0x216078);
        for (x, y, w) in [
            (548, 106, 128),
            (571, 113, 67),
            (590, 119, 54),
            (570, 127, 72),
            (595, 136, 36),
            (610, 142, 28),
        ] {
            self.fill(rect(x, y, w, 2), 0xffc47c);
        }
        for (x, y, w) in [
            (382, 118, 100),
            (456, 131, 68),
            (657, 116, 51),
            (627, 128, 76),
            (392, 140, 58),
        ] {
            self.fill(rect(x, y, w, 2), 0x49a09c);
        }
        self.shape(
            &[
                (0, 98),
                (270, 98),
                (373, 117),
                (437, 138),
                (504, 146),
                (0, 146),
            ],
            0x102e43,
        );
        self.shape(&[(0, 130), (285, 125), (440, 146), (0, 146)], DEEP);
        self.shape(&[(642, 146), (723, 125), (828, 101), (828, 146)], DEEP);
        for (x, y, h) in [
            (297, 131, 66),
            (329, 135, 83),
            (364, 141, 58),
            (401, 144, 34),
            (698, 139, 35),
            (733, 139, 73),
            (764, 130, 105),
            (799, 132, 84),
            (825, 128, 113),
        ] {
            self.fill(rect(x - 2, y - h / 2, 4, h / 2 + 2), DEEP);
            for i in 0..3 {
                let w = h * (i + 3) / 24;
                let top = y - h + i * h / 5;
                self.shape(
                    &[
                        (x, top),
                        (x - w, top + h * 9 / 20),
                        (x + w, top + h * 9 / 20),
                    ],
                    DEEP,
                );
            }
        }
        self.text(
            rect(32, 17, 240, 22),
            "G E O T H I T E     /     3 D   T O U R",
            13,
            true,
            TEAL,
            false,
        );
        self.text(rect(29, 36, 257, 64), "Minnesota", 49, true, PAPER, false);
        self.text(
            rect(33, 99, 245, 23),
            "Twelve places to explore",
            16,
            false,
            SOFT,
            false,
        );
        self.text(
            rect(30, 155, 307, 39),
            "Choose a starting point",
            21,
            true,
            PAPER,
            false,
        );
        for (i, name) in ["RIVER TOWNS", "UP NORTH", "FIELD NOTES"]
            .iter()
            .enumerate()
        {
            self.text(
                rect(31 + i as i32 * 260, 209, 224, 20),
                name,
                13,
                true,
                TEAL,
                false,
            );
        }
        self.text(
            rect(31, 530, 767, 30),
            "Choose a place to open its 3D view. Close the scene to return here.",
            15,
            false,
            SOFT,
            false,
        );
    }
    fn button(&self, item: &DRAWITEMSTRUCT) {
        let id = item.CtlID as usize;
        let time = id >= 200;
        let active = time && id - 200 == TIME.get();
        let focus = item.itemState & ODS_FOCUS != 0;
        let hot = HOVER.get() == item.hwndItem || focus;
        let bg = if active {
            TEAL
        } else if item.itemState & ODS_SELECTED != 0 {
            0x325d64
        } else if hot {
            0x234c58
        } else {
            0x122f3d
        };
        self.fill(item.rcItem, bg);
        if focus {
            // SAFETY: The rectangle belongs to this Windows-supplied control.
            unsafe {
                gdi::FrameRect(self.0, &item.rcItem, gdi::GetStockObject(gdi::WHITE_BRUSH));
            }
        }
        if time {
            self.text(
                item.rcItem,
                TIMES[id - 200].0,
                15,
                true,
                if active { DEEP } else { PAPER },
                true,
            );
        } else {
            let stop = &STOPS[id - 100];
            self.text(rect(16, 6, 211, 28), stop.name, 19, true, PAPER, false);
            self.text(rect(16, 33, 211, 22), stop.detail, 14, false, SOFT, false);
            self.text(rect(215, 9, 23, 43), "›", 26, false, TEAL, true);
        }
    }
}

impl Drop for Canvas {
    fn drop(&mut self) {
        // SAFETY: The paired SaveDC happened on this borrowed DC.
        unsafe {
            gdi::RestoreDC(self.0, self.1);
        }
    }
}

fn tick(hwnd: HWND) {
    let result = PLAYER.with_borrow_mut(|child| {
        let status = child.as_mut()?.try_wait().transpose()?;
        *child = None;
        Some(status)
    });
    if let Some(status) = result {
        // SAFETY: This callback runs on the thread owning the window.
        unsafe {
            win::ShowWindow(hwnd, win::SW_RESTORE);
        }
        if !status.is_ok_and(|s| s.success()) {
            notice(
                hwnd,
                "The 3D view closed unexpectedly. Check that the complete folder was extracted before opening the tour.",
            );
        }
    }
}

unsafe extern "system" fn window(hwnd: HWND, msg: u32, w: WPARAM, l: LPARAM) -> LRESULT {
    // SAFETY: Windows dispatches these messages on the UI thread. A paint
    // DC is returned before EndPaint. DRAWITEMSTRUCT lives for this message.
    unsafe {
        match msg {
            win::WM_PAINT => {
                let mut ps: gdi::PAINTSTRUCT = std::mem::zeroed();
                let dc = gdi::BeginPaint(hwnd, &mut ps);
                Canvas::new(dc).scenery();
                gdi::EndPaint(hwnd, &ps);
            }
            win::WM_DRAWITEM if l != 0 && ((100..112).contains(&w) || (200..203).contains(&w)) => {
                let item = &*(l as *const DRAWITEMSTRUCT);
                Canvas::new(item.hDC).button(item);
                return 1;
            }
            win::WM_COMMAND => match w & 0xffff {
                id @ 100..=111 if PLAYER.with_borrow(Option::is_none) => {
                    match launch(&STOPS[id - 100]) {
                        Ok(child) => {
                            PLAYER.set(Some(child));
                            win::ShowWindow(hwnd, win::SW_MINIMIZE);
                        }
                        Err(error) => notice(hwnd, &error.to_string()),
                    }
                }
                id @ 200..=202 => {
                    TIME.set(id - 200);
                    for i in 200..203 {
                        gdi::InvalidateRect(win::GetDlgItem(hwnd, i), ptr::null(), 0);
                    }
                }
                _ => {}
            },
            win::WM_TIMER => tick(hwnd),
            win::WM_DESTROY => win::PostQuitMessage(0),
            _ => return win::DefWindowProcW(hwnd, msg, w, l),
        }
    }
    0
}

fn run() -> io::Result<()> {
    let class = wide("GeothiteMinnesotaTour");
    // SAFETY: All controls belong to this thread. The class and its function
    // pointer remain live through the message loop, and Windows copies captions
    // at creation. Message buffers are initialized before they are inspected.
    unsafe {
        HiDpi::SetProcessDpiAwarenessContext(HiDpi::DPI_AWARENESS_CONTEXT_SYSTEM_AWARE);
        let scale = HiDpi::GetDpiForSystem() as f32 / 96.;
        let mut area = RECT {
            left: 0,
            top: 0,
            right: win::GetSystemMetrics(win::SM_CXSCREEN),
            bottom: win::GetSystemMetrics(win::SM_CYSCREEN),
        };
        win::SystemParametersInfoW(win::SPI_GETWORKAREA, 0, ptr::from_mut(&mut area).cast(), 0);
        let (sw, sh) = (area.right - area.left, area.bottom - area.top);
        SCALE.set(
            scale
                .min((sw - 36) as f32 / WIDTH as f32)
                .min((sh - 80) as f32 / HEIGHT as f32),
        );
        let instance = LibraryLoader::GetModuleHandleW(ptr::null());
        let wc = win::WNDCLASSW {
            lpfnWndProc: Some(window),
            hInstance: instance,
            lpszClassName: class.as_ptr(),
            hCursor: win::LoadCursorW(0, win::IDC_ARROW),
            ..std::mem::zeroed()
        };
        if win::RegisterClassW(&wc) == 0 {
            return Err(io::Error::last_os_error());
        }
        let style = win::WS_CAPTION | win::WS_SYSMENU | win::WS_MINIMIZEBOX | win::WS_CLIPCHILDREN;
        let mut bounds = rect(0, 0, WIDTH, HEIGHT);
        win::AdjustWindowRect(&mut bounds, style, 0);
        let (width, height) = (bounds.right - bounds.left, bounds.bottom - bounds.top);
        let hwnd = win::CreateWindowExW(
            0,
            class.as_ptr(),
            wide("Minnesota  ·  Geothite 3D Tour").as_ptr(),
            style,
            area.left + (sw - width) / 2,
            area.top + (sh - height) / 2,
            width,
            height,
            0,
            0,
            instance,
            ptr::null(),
        );
        if hwnd == 0 {
            return Err(io::Error::last_os_error());
        }
        let button = |id: isize, r: RECT, title: &str| -> io::Result<()> {
            let control = win::CreateWindowExW(
                0,
                wide("BUTTON").as_ptr(),
                wide(title).as_ptr(),
                win::WS_CHILD | win::WS_VISIBLE | win::WS_TABSTOP | win::BS_OWNERDRAW as u32,
                r.left,
                r.top,
                r.right - r.left,
                r.bottom - r.top,
                hwnd,
                id,
                instance,
                ptr::null(),
            );
            if control == 0 {
                return Err(io::Error::last_os_error());
            }
            Ok(())
        };
        for (i, stop) in STOPS.iter().enumerate() {
            let n = i as i32;
            button(
                100 + i as isize,
                rect(30 + 260 * (n / 4), 237 + (n % 4) * 73, 248, 64),
                &format!("{} — {}", stop.name, stop.detail),
            )?;
        }
        for (i, &(time, _)) in TIMES.iter().enumerate() {
            button(
                200 + i as isize,
                rect(470 + 111 * i as i32, 159, 106, 34),
                time,
            )?;
        }
        if win::SetTimer(hwnd, 1, 500, None) == 0 {
            return Err(io::Error::last_os_error());
        }
        win::ShowWindow(hwnd, win::SW_SHOW);
        keys::SetFocus(win::GetDlgItem(hwnd, 100));
        let mut message: win::MSG = std::mem::zeroed();
        loop {
            match win::GetMessageW(&mut message, 0, 0, 0) {
                0 => return Ok(()),
                -1 => return Err(io::Error::last_os_error()),
                _ => {}
            }
            if message.message == win::WM_MOUSEMOVE {
                let next = if message.hwnd == hwnd {
                    0
                } else {
                    message.hwnd
                };
                let old = HOVER.replace(next);
                if old != next {
                    for button in [old, next] {
                        if button != 0 {
                            gdi::InvalidateRect(button, ptr::null(), 0);
                        }
                    }
                }
            }
            if message.message == win::WM_KEYDOWN {
                if message.wParam == keys::VK_ESCAPE as usize {
                    win::DestroyWindow(hwnd);
                    continue;
                }
                if message.wParam == keys::VK_RETURN as usize {
                    let focus = keys::GetFocus();
                    if win::GetParent(focus) == hwnd {
                        win::SendMessageW(focus, win::BM_CLICK, 0, 0);
                    }
                    continue;
                }
            }
            if win::IsDialogMessageW(hwnd, &message) == 0 {
                win::TranslateMessage(&message);
                win::DispatchMessageW(&message);
            }
        }
    }
}

fn main() -> ExitCode {
    let check = env::args_os().nth(1).is_some_and(|flag| flag == "--check");
    let result = bundle().and_then(|_| if check { Ok(()) } else { run() });
    if let Err(error) = result {
        if check {
            eprintln!("{error}");
        } else {
            notice(0, &error.to_string());
        }
        return ExitCode::FAILURE;
    }
    ExitCode::SUCCESS
}
