//! # plugin_interface
//!
//! Общие FFI-типы для хоста и плагинов.
//!
//! Крейт экспортирует псевдоним [`ProcessImageFn`] — тип указателя на функцию
//! `process_image`, которую должен экспортировать каждый плагин. Использование
//! единственного общего типа гарантирует, что сигнатура не расходится между
//! хостом и реализациями плагинов.

use core::ffi::c_char;

pub type ProcessImageFn =
    unsafe extern "C" fn(width: u32, height: u32, rgba_data: *mut u8, params: *const c_char);
