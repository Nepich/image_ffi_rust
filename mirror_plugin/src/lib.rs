//! # mirror_plugin
//!
//! Плагин зеркального отражения изображения.
//!
//! Экспортирует функцию `process_image` с C-совместимой сигнатурой. Параметры
//! передаются в виде строки `key=value`, разделённой запятыми.
//!
//! ## Параметры (`--params`)
//!
//! ```text
//! horizontal=true,vertical=false
//! ```
//!
//! | Ключ | Тип | По умолчанию | Описание |
//! |------|-----|--------------|---------|
//! | `horizontal` | bool | `false` | Отразить по горизонтали (зеркало слева/справа) |
//! | `vertical` | bool | `false` | Отразить по вертикали (зеркало сверху/снизу) |
//!
//! Неизвестные ключи игнорируются. Некорректные значения трактуются как `false`.
//!
//! ## Безопасность
//!
//! Тело `process_image` обёрнуто в [`std::panic::catch_unwind`]: паника не
//! пересекает FFI-границу. При перехвате паники буфер остаётся без изменений,
//! ошибка выводится в stderr.

use std::ffi::CStr;
use std::os::raw::c_char;

pub fn mirror_horizontal(width: u32, height: u32, rgba: &mut [u8]) {
    for row in 0..height {
        for col in 0..width / 2 {
            let left_start = (row * width + col) as usize * 4;
            let right_start = (row * width + (width - 1 - col)) as usize * 4;
            for i in 0..4 {
                rgba.swap(left_start + i, right_start + i)
            }
        }
    }
}

pub fn mirror_vertical(width: u32, height: u32, rgba: &mut [u8]) {
    for row in 0..height / 2 {
        for col in 0..width {
            let top_start = (row * width + col) as usize * 4;
            let bottom_start = ((height - 1 - row) * width + col) as usize * 4;
            for i in 0..4 {
                rgba.swap(top_start + i, bottom_start + i);
            }
        }
    }
}

pub struct MirrorParams {
    pub horizontal: bool,
    pub vertical: bool,
}

impl MirrorParams {
    pub fn parse(params: &str) -> Self {
        let mut horizontal = false;
        let mut vertical = false;

        for part in params.split(",") {
            let mut kv = part.splitn(2, "=");
            let key = kv.next().unwrap_or("").trim();
            let value = kv.next().unwrap_or("").trim();
            match key {
                "horizontal" => horizontal = value == "true",
                "vertical" => vertical = value == "true",
                _ => {}
            }
        }
        Self { horizontal, vertical }
    }
}

#[unsafe(no_mangle)]
pub extern "C" fn process_image(
    width: u32,
    height: u32,
    rgba_data: *mut u8,
    params: *const c_char,
) {
    let result = std::panic::catch_unwind(|| {
        let params_cstr = unsafe {CStr::from_ptr(params)};
        let params_str = params_cstr.to_str().unwrap_or("");
        let mirror_params = MirrorParams::parse(params_str);
        let rgba_slice = unsafe {core::slice::from_raw_parts_mut(rgba_data, (width * height *4) as usize)};
        if mirror_params.horizontal {
            mirror_horizontal(width, height, rgba_slice);
        }
        if mirror_params.vertical {
            mirror_vertical(width, height, rgba_slice); 
        }
    });

    if result.is_err() {
        eprintln!("Error processing image in mirror plugin");
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_mirror_params_parse() {
        let params = "horizontal=true,vertical=false";
        let mirror_params = MirrorParams::parse(params);
        assert_eq!(mirror_params.horizontal, true);
        assert_eq!(mirror_params.vertical, false);
    }

    #[test]
    fn test_mirror_params_parse_empty() {
        let params = "";
        let mirror_params = MirrorParams::parse(params);
        assert_eq!(mirror_params.horizontal, false);
        assert_eq!(mirror_params.vertical, false);
    }

    #[test]
    fn test_mirror_params_parse_invalid() {
        let params = "foo=bar, vertical=true";
        let mirror_params = MirrorParams::parse(params);
        assert_eq!(mirror_params.horizontal, false);
        assert_eq!(mirror_params.vertical, true);
    }

    #[test]
    fn test_mirror_params_parse_invalid_value() {
        let params = "horizontal=maybe, vertical=1";
        let mirror_params = MirrorParams::parse(params);
        assert_eq!(mirror_params.horizontal, false);
        assert_eq!(mirror_params.vertical, false);
    }

    #[test]
    fn test_mirror_horizontal() {
        let mut data = vec![
            1, 0, 0, 255,
            2, 0, 0, 255,
            3, 0, 0, 255,
            4, 0, 0, 255,
        ];
        mirror_horizontal(2, 2, &mut data);
        assert_eq!(data, vec![
            2, 0, 0, 255,
            1, 0, 0, 255,
            4, 0, 0, 255,
            3, 0, 0, 255,
        ]);
    }

    #[test]
    fn test_mirror_vertical() {
        let mut data = vec![
            1, 0, 0, 255,
            2, 0, 0, 255,
            3, 0, 0, 255,
            4, 0, 0, 255,
        ];
        mirror_vertical(2, 2, &mut data);
        assert_eq!(data, vec![
            3, 0, 0, 255,
            4, 0, 0, 255,
            1, 0, 0, 255,
            2, 0, 0, 255,
        ]);
    }

    #[test]
    fn test_mirror_both() {
        let mut data = vec![
            1, 0, 0, 255,
            2, 0, 0, 255,
            3, 0, 0, 255,
            4, 0, 0, 255,
        ];
        mirror_horizontal(2,2, &mut data);
        mirror_vertical(2, 2, &mut data);
        assert_eq!(data, vec![
            4, 0, 0, 255,
            3, 0, 0, 255,
            2, 0, 0, 255,
            1, 0, 0, 255,
        ]);
    }
}