use super::system::wide;
use std::collections::HashMap;
use std::ptr::null_mut;
use windows_sys::Win32::Foundation::CloseHandle;
use windows_sys::Win32::Storage::FileSystem::{GetFileVersionInfoSizeW, GetFileVersionInfoW, VerQueryValueW};
use windows_sys::Win32::System::Threading::{
    OpenProcess, QueryFullProcessImageNameW, PROCESS_QUERY_LIMITED_INFORMATION,
};

const WINDOWS_ITSELF: &str = "Windows";
const WINDOWS_FILES: [&str; 4] = ["", "System", "svchost.exe", "lsass.exe"];

#[derive(Default)]
pub struct Names(HashMap<String, String>);

impl Names {
    pub fn of(&mut self, id: u32, file: &str) -> String {
        if WINDOWS_FILES.contains(&file) {
            return WINDOWS_ITSELF.to_string();
        }
        if let Some(name) = self.0.get(file) {
            return name.clone();
        }
        let name = path_of(id).and_then(|path| description(&path)).unwrap_or_else(|| tidy(file));
        self.0.insert(file.to_string(), name.clone());
        name
    }
}

fn tidy(file: &str) -> String {
    let stem = file.strip_suffix(".exe").unwrap_or(file);
    let mut letters = stem.chars();
    letters.next().map_or(String::new(), |first| first.to_uppercase().chain(letters).collect())
}

fn path_of(id: u32) -> Option<Vec<u16>> {
    unsafe {
        let process = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, 0, id);
        if process.is_null() {
            return None;
        }
        let mut path = vec![0u16; 2048];
        let mut length = path.len() as u32 - 1;
        let found = QueryFullProcessImageNameW(process, 0, path.as_mut_ptr(), &mut length);
        CloseHandle(process);
        path.truncate(length as usize + 1);
        (found != 0).then_some(path)
    }
}

fn description(path: &[u16]) -> Option<String> {
    unsafe {
        let size = GetFileVersionInfoSizeW(path.as_ptr(), null_mut());
        if size == 0 {
            return None;
        }
        let mut info = vec![0u32; size as usize / 4 + 1];
        if GetFileVersionInfoW(path.as_ptr(), 0, size, info.as_mut_ptr().cast()) == 0 {
            return None;
        }
        let mut value = null_mut();
        let mut length = 0;
        let languages = wide(r"\VarFileInfo\Translation");
        if VerQueryValueW(info.as_ptr().cast(), languages.as_ptr(), &mut value, &mut length) == 0 || length < 4 {
            return None;
        }
        let [language, page] = *value.cast::<[u16; 2]>();
        let entry = wide(&format!(r"\StringFileInfo\{language:04x}{page:04x}\FileDescription"));
        if VerQueryValueW(info.as_ptr().cast(), entry.as_ptr(), &mut value, &mut length) == 0 || length == 0 {
            return None;
        }
        let text = String::from_utf16_lossy(std::slice::from_raw_parts(value.cast::<u16>(), length as usize));
        let text = text.trim_end_matches('\0').trim();
        (!text.is_empty()).then(|| text.to_string())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn file_names_are_tidied() {
        assert_eq!(tidy("steam.exe"), "Steam");
        assert_eq!(tidy("node"), "Node");
        assert_eq!(tidy(""), "");
    }

    #[test]
    fn system_services_are_called_windows() {
        assert_eq!(Names::default().of(4, "System"), "Windows");
    }
}
