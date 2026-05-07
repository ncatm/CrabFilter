use std::ffi::CString;
use std::path::{Path, PathBuf};

use libloading::{Library, Symbol};

use crate::error::{AppError, Result};

type ProcessImageFn = unsafe extern "C" fn(
    width: u32,
    height: u32,
    rgba_data: *mut u8,
    params: *const std::ffi::c_char,
);

/// Возвращает ожидаемое имя файла динамической библиотеки для данного имени плагина и ОС.
pub fn plugin_library_filename(plugin_name: &str) -> String {
    #[cfg(target_os = "windows")]
    {
        format!("{plugin_name}.dll")
    }
    #[cfg(target_os = "macos")]
    {
        format!("lib{plugin_name}.dylib")
    }
    #[cfg(all(unix, not(target_os = "macos")))]
    {
        format!("lib{plugin_name}.so")
    }
}

fn resolve_plugin_path(plugin_dir: &Path, plugin_name: &str) -> PathBuf {
    plugin_dir.join(plugin_library_filename(plugin_name))
}

/// Загружает `process_image` из библиотеки в `plugin_dir`, вызывает её и держит библиотеку
/// загруженной до завершения вызова (важно для корректного FFI).
pub fn run_plugin(
    plugin_dir: &Path,
    plugin_name: &str,
    width: u32,
    height: u32,
    rgba: &mut [u8],
    params: &str,
) -> Result<()> {
    if !plugin_dir.is_dir() {
        return Err(AppError::PluginDirNotFound(plugin_dir.to_path_buf()));
    }

    let lib_path = resolve_plugin_path(plugin_dir, plugin_name);
    if !lib_path.is_file() {
        return Err(AppError::PluginLibraryNotFound(lib_path));
    }

    // Библиотека должна жить весь вызов плагина.
    let lib = unsafe { Library::new(&lib_path) }?;

    let process: Symbol<ProcessImageFn> = unsafe {
        lib.get(b"process_image")
            .map_err(|e| AppError::PluginSymbol(e.to_string()))?
    };

    let expected = (width as usize)
        .checked_mul(height as usize)
        .and_then(|n| n.checked_mul(4))
        .ok_or(AppError::RgbaBufferSize)?;
    if rgba.len() != expected {
        return Err(AppError::RgbaBufferSize);
    }

    let c_params = CString::new(params)?;

    // SAFETY: `process_image` по контракту не сохраняет указатели после возврата;
    // `rgba` — непрерывный буфер нужной длины; `c_params` живёт до конца вызова.
    unsafe {
        process(
            width,
            height,
            rgba.as_mut_ptr(),
            c_params.as_ptr(),
        );
    }

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn plugin_filename_macos_windows_linux() {
        let name = plugin_library_filename("mirror");
        #[cfg(target_os = "macos")]
        assert_eq!(name, "libmirror.dylib");
        #[cfg(target_os = "windows")]
        assert_eq!(name, "mirror.dll");
        #[cfg(all(unix, not(target_os = "macos")))]
        assert_eq!(name, "libmirror.so");
    }
}
