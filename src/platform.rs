use std::path::PathBuf;

const FOLDER: &str = "PC Orchestra";

pub fn settings_path() -> Option<PathBuf> {
    system::settings_folder().map(|folder| folder.join(FOLDER).join("settings.txt"))
}

pub fn crash_path() -> Option<PathBuf> {
    system::settings_folder().map(|folder| folder.join(FOLDER).join("crash.txt"))
}

pub use system::{is_minimised, music_folder, prepare_window, show_crash};

#[cfg(not(windows))]
fn home() -> Option<PathBuf> {
    std::env::var_os("HOME").filter(|home| !home.is_empty()).map(PathBuf::from)
}

#[cfg(windows)]
mod system {
    use std::ffi::OsString;
    use std::os::windows::ffi::OsStringExt;
    use std::path::PathBuf;
    use std::ptr::null_mut;
    use std::sync::atomic::{AtomicIsize, Ordering};
    use windows_sys::core::BOOL;
    use windows_sys::Win32::Foundation::{HWND, LPARAM, LRESULT, RECT, WPARAM};
    use windows_sys::Win32::Graphics::Gdi::{
        GetMonitorInfoW, MonitorFromWindow, MONITORINFO, MONITOR_DEFAULTTONEAREST,
    };
    use windows_sys::Win32::System::Com::CoTaskMemFree;
    use windows_sys::Win32::System::Threading::GetCurrentThreadId;
    use windows_sys::Win32::UI::Input::KeyboardAndMouse::{ReleaseCapture, SetCapture};
    use windows_sys::Win32::UI::Shell::{DragAcceptFiles, FOLDERID_Music, SHGetKnownFolderPath};
    use windows_sys::Win32::UI::WindowsAndMessaging::*;

    static WINDOW: AtomicIsize = AtomicIsize::new(0);
    static MINIQUAD: AtomicIsize = AtomicIsize::new(0);
    const SMALLEST: (i32, i32) = (480, 340);

    pub fn settings_folder() -> Option<PathBuf> {
        std::env::var_os("APPDATA").map(PathBuf::from)
    }

    pub fn music_folder() -> Option<PathBuf> {
        unsafe {
            let mut path = null_mut();
            let found = SHGetKnownFolderPath(&FOLDERID_Music, 0, null_mut(), &mut path) >= 0;
            let folder = found.then(|| {
                let length = (0..).take_while(|index| *path.add(*index) != 0).count();
                PathBuf::from(OsString::from_wide(std::slice::from_raw_parts(path, length)))
            });
            CoTaskMemFree(path.cast());
            folder
        }
    }

    pub fn is_minimised() -> bool {
        let window = WINDOW.load(Ordering::Relaxed);
        window != 0 && unsafe { IsIconic(window as HWND) != 0 }
    }

    pub fn show_crash(text: &str) {
        let wide = |text: &str| text.encode_utf16().chain([0]).collect::<Vec<u16>>();
        unsafe { MessageBoxW(null_mut(), wide(text).as_ptr(), wide("PC Orchestra").as_ptr(), MB_ICONERROR) };
    }

    pub fn prepare_window() {
        unsafe { EnumThreadWindows(GetCurrentThreadId(), Some(take_window), 0) };
    }

    unsafe extern "system" fn take_window(window: HWND, _: LPARAM) -> BOOL {
        if IsWindowVisible(window) == 0 || WINDOW.load(Ordering::Relaxed) != 0 {
            return 1;
        }
        WINDOW.store(window as isize, Ordering::Relaxed);
        MINIQUAD.store(SetWindowLongPtrW(window, GWLP_WNDPROC, handle as *const () as isize), Ordering::Relaxed);
        DragAcceptFiles(window, 0);
        let mut monitor = MONITORINFO { cbSize: size_of::<MONITORINFO>() as u32, ..std::mem::zeroed() };
        let mut now: RECT = std::mem::zeroed();
        if GetMonitorInfoW(MonitorFromWindow(window, MONITOR_DEFAULTTONEAREST), &mut monitor) != 0
            && GetWindowRect(window, &mut now) != 0
        {
            let (x, y, w, h) = fitted(now, monitor.rcWork);
            MoveWindow(window, x, y, w, h, 1);
        }
        1
    }

    unsafe extern "system" fn handle(window: HWND, message: u32, w: WPARAM, l: LPARAM) -> LRESULT {
        if message == WM_GETMINMAXINFO {
            let limits = l as *mut MINMAXINFO;
            (*limits).ptMinTrackSize.x = SMALLEST.0;
            (*limits).ptMinTrackSize.y = SMALLEST.1;
            return 0;
        }
        match message {
            WM_LBUTTONDOWN => _ = SetCapture(window),
            WM_LBUTTONUP => _ = ReleaseCapture(),
            _ => {}
        }
        type Handler = unsafe extern "system" fn(HWND, u32, WPARAM, LPARAM) -> LRESULT;
        let previous = MINIQUAD.load(Ordering::Relaxed);
        CallWindowProcW(std::mem::transmute::<isize, Option<Handler>>(previous), window, message, w, l)
    }

    fn fitted(window: RECT, room: RECT) -> (i32, i32, i32, i32) {
        let w = (window.right - window.left).min(room.right - room.left);
        let h = (window.bottom - window.top).min(room.bottom - room.top);
        let x = room.left + (room.right - room.left - w) / 2;
        let y = room.top + (room.bottom - room.top - h) / 2;
        (x, y, w, h)
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        #[test]
        fn a_window_bigger_than_the_screen_is_made_to_fit() {
            let laptop = RECT { left: 0, top: 0, right: 1366, bottom: 728 };
            let big = RECT { left: 100, top: 100, right: 1300, bottom: 890 };
            assert_eq!(fitted(big, laptop), (83, 0, 1200, 728));
        }

        #[test]
        fn the_music_folder_is_found() {
            assert!(music_folder().is_some());
        }

        #[test]
        fn no_window_is_not_minimised() {
            assert!(!is_minimised());
        }
    }
}

#[cfg(target_os = "macos")]
mod system {
    use super::home;
    use std::path::PathBuf;

    pub fn settings_folder() -> Option<PathBuf> {
        home().map(|home| home.join("Library/Application Support"))
    }

    pub fn music_folder() -> Option<PathBuf> {
        home().map(|home| home.join("Music"))
    }

    pub fn is_minimised() -> bool {
        false
    }

    pub fn prepare_window() {}

    pub fn show_crash(text: &str) {
        eprintln!("{text}");
    }
}

#[cfg(not(any(windows, target_os = "macos")))]
mod system {
    use super::home;
    use std::path::PathBuf;
    use std::process::Command;

    pub fn settings_folder() -> Option<PathBuf> {
        let chosen = std::env::var_os("XDG_CONFIG_HOME").filter(|path| !path.is_empty()).map(PathBuf::from);
        chosen.or_else(|| home().map(|home| home.join(".config")))
    }

    pub fn music_folder() -> Option<PathBuf> {
        let output = Command::new("xdg-user-dir").arg("MUSIC").output().ok();
        let path = output.and_then(|output| String::from_utf8(output.stdout).ok()).map(|path| path.trim().to_string());
        let named =
            path.filter(|path| path.starts_with('/')).map(PathBuf::from).filter(|path| Some(path) != home().as_ref());
        named.or_else(|| home().map(|home| home.join("Music")))
    }

    pub fn is_minimised() -> bool {
        false
    }

    pub fn prepare_window() {}

    pub fn show_crash(text: &str) {
        eprintln!("{text}");
    }
}
