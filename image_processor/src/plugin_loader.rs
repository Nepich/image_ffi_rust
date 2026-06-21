//! Динамическая загрузка плагинов через [`libloading`].
//!
//! Единственная публичная функция [`load_and_run_plugin`] конструирует путь к библиотеке,
//! загружает символ `process_image` и вызывает его, соблюдая требования безопасности FFI:
//! - [`Library`] живёт не короче [`Symbol`] и вызова плагина;
//! - [`CString`] с параметрами живёт до возврата из плагина.

use crate::error::AppError;
use libloading::{Library, Symbol};
use plugin_interface::ProcessImageFn;

pub fn load_and_run_plugin(
    width: u32,
    height: u32,
    rgba_data: &mut [u8],
    plugin_path: &str, 
    plugin_name: &str, 
    plugin_args: &str
) -> Result<(), AppError> {
    let lib_name = if cfg!(target_os = "windows") {
        format!("{}_plugin.dll", plugin_name)
    } else if cfg!(target_os = "macos") {
        format!("lib{}_plugin.dylib", plugin_name)
    } else {
        format!("lib{}_plugin.so", plugin_name)
    };
    let full_path = format!("{}/{}", plugin_path, lib_name);
    // SAFETY: путь к библиотеке проверен на уровне ОС; загрузка разделяемой библиотеки требует unsafe
    let lib  = unsafe { Library::new(&full_path) }
        .map_err(|e| AppError::PluginLoadError(e.to_string()))?;
    // SAFETY: lib живёт дольше func и вызова плагина
    let func: Symbol<ProcessImageFn> = unsafe { lib.get(b"process_image\0") }
        .map_err(|e| AppError::UnknownPluginFunc(e.to_string()))?;
    let c_args = std::ffi::CString::new(plugin_args)
        .map_err(|e| AppError::PluginProcessError(e.to_string()))?;
    // SAFETY: rgba_data валиден, c_args живёт до конца вызова
    unsafe {
        func(width, height, rgba_data.as_mut_ptr(), c_args.as_ptr());
    };
    Ok(())
}