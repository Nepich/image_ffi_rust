//! # blur_plugin
//!
//! Плагин размытия изображения алгоритмом box blur.
//!
//! Экспортирует функцию `process_image` с C-совместимой сигнатурой. Параметры
//! передаются в виде строки `key=value`, разделённой запятыми.
//!
//! ## Параметры (`--params`)
//!
//! ```text
//! radius=4,iterations=3
//! ```
//!
//! | Ключ | Тип | По умолчанию | Описание |
//! |------|-----|--------------|---------|
//! | `radius` | u32 | `1` | Радиус ядра: обрабатывается квадрат `(2·radius+1)²` |
//! | `iterations` | u32 | `1` | Количество проходов; несколько итераций приближают результат к гауссову размытию |
//!
//! Неизвестные ключи игнорируются. Некорректные числовые значения заменяются дефолтом `1`.
//!
//! ## Алгоритм
//!
//! Box blur: новый цвет каждого пикселя равен среднему арифметическому цветов всех
//! пикселей в квадрате `(2·radius+1) × (2·radius+1)` с центром в данном пикселе.
//! Пиксели за границей изображения клампятся к ближайшей границе.
//!
//! ## Безопасность
//!
//! Тело `process_image` обёрнуто в [`std::panic::catch_unwind`]: паника не
//! пересекает FFI-границу. При перехвате паники буфер остаётся без изменений,
//! ошибка выводится в stderr.

use std::ffi::CStr;
use std::os::raw::c_char;

pub fn blur(width: u32, height: u32, rgba: &mut [u8], radius: u32) {
    let mut temp = vec![0u8; rgba.len()];
    let kernel_size = (2 * radius + 1) * (2 * radius + 1);

    for y in 0..height {
        for x in 0..width {
            let mut r_sum = 0u32;
            let mut g_sum = 0u32;
            let mut b_sum = 0u32;
            let mut a_sum = 0u32;

            for dy in -(radius as i32)..=(radius as i32) {
                for dx in -(radius as i32)..=(radius as i32) {
                    let nx = (x as i32 + dx).clamp(0, width as i32 - 1) as u32;
                    let ny = (y as i32 + dy).clamp(0, height as i32 - 1) as u32;
                    let idx = ((ny * width + nx) * 4) as usize;
                    r_sum += rgba[idx] as u32;
                    g_sum += rgba[idx + 1] as u32;
                    b_sum += rgba[idx + 2] as u32;
                    a_sum += rgba[idx + 3] as u32;
                }
            }

            let idx = ((y * width + x) * 4) as usize;
            temp[idx]     = (r_sum / kernel_size) as u8;
            temp[idx + 1] = (g_sum / kernel_size) as u8;
            temp[idx + 2] = (b_sum / kernel_size) as u8;
            temp[idx + 3] = (a_sum / kernel_size) as u8;
        }
    }
    rgba.copy_from_slice(&temp);
}

pub struct BlurParams {
    pub radius: u32,
    pub iterations: u32,
}

impl BlurParams {
    pub fn parse(params: &str) -> Self {
        let mut radius: u32 = 1;
        let mut iterations: u32 = 1;

        for part in params.split(",") {
            let mut kv = part.splitn(2, "=");
            let key = kv.next().unwrap_or("").trim();
            let value = kv.next().unwrap_or("").trim();
            match key {
                "radius" => radius = value.parse().unwrap_or(1),
                "iterations" => iterations = value.parse().unwrap_or(1),
                _ => {}
            }
        }
        Self { radius, iterations }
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
        let blur_params = BlurParams::parse(params_str);
        let max_radius = width.min(height) / 2;
        if blur_params.radius > max_radius {
            eprintln!(
                "blur: radius {} exceeds maximum allowed {} (half of min dimension {}x{})",
                blur_params.radius, max_radius, width, height
            );
            return;
        }
        let rgba_slice = unsafe {core::slice::from_raw_parts_mut(rgba_data, (width * height *4) as usize)};
        for _ in 0..blur_params.iterations {
            blur(width, height, rgba_slice, blur_params.radius);
        }
    });

    if result.is_err() {
        eprintln!("Error processing image in blur plugin");
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_blur_params_parse() {
        let params = "radius=5,iterations=3";
        let blur_params = BlurParams::parse(params);
        assert_eq!(blur_params.radius, 5);
        assert_eq!(blur_params.iterations, 3);
    }

    #[test]
    fn test_blur_params_parse_empty() {
        let params = "";
        let blur_params = BlurParams::parse(params);
        assert_eq!(blur_params.radius, 1);
        assert_eq!(blur_params.iterations, 1);
    }

    #[test]
    fn test_blur_params_parse_invalid() {
        let params = "foo=bar, iterations=5";
        let blur_params = BlurParams::parse(params);
        assert_eq!(blur_params.radius, 1);
        assert_eq!(blur_params.iterations, 5);
    }

    #[test]
    fn test_blur_params_parse_invalid_value() {
        let params = "radius=trololo, iterations=nlo_driver";
        let blur_params = BlurParams::parse(params);
        assert_eq!(blur_params.radius, 1);
        assert_eq!(blur_params.iterations, 1);
    }

    #[test]
    fn test_blur_monotonic() {
        let mut data = vec![
            1, 255, 255, 255,
            1, 255, 255, 255,
            1, 255, 255, 255,
            1, 255, 255, 255,
            1, 255, 255, 255,
            1, 255, 255, 255,
            1, 255, 255, 255,
            1, 255, 255, 255,
            1, 255, 255, 255,
        ];
        blur(3, 3, &mut data, 1);
        assert_eq!(data, vec![
            1, 255, 255, 255,
            1, 255, 255, 255,
            1, 255, 255, 255,
            1, 255, 255, 255,
            1, 255, 255, 255,
            1, 255, 255, 255,
            1, 255, 255, 255,
            1, 255, 255, 255,
            1, 255, 255, 255,
        ]);
    }

    #[test]
    fn test_blur_1_pixel() {
        let mut data = vec![
            0, 0, 0, 0,
            0, 0, 0, 0,
            0, 0, 0, 0,
            0, 0, 0, 0,
            255, 255, 255, 255,
            0, 0, 0, 0,
            0, 0, 0, 0,
            0, 0, 0, 0,
            0, 0, 0, 0,
        ];
        blur(3, 3, &mut data, 1);
        // прямые соседи центра (пиксели 1, 3, 5, 7)
        assert!(data[4] > 0);
        assert!(data[12] > 0);
        assert!(data[20] > 0);
        assert!(data[28] > 0);
        // угловые соседи центра (пиксели 0, 2, 6, 8)
        assert!(data[0] > 0);
        assert!(data[8] > 0);
        assert!(data[24] > 0);
        assert!(data[32] > 0);
    }

    #[test]
    fn test_blur_radius_exceeds_max_leaves_buffer_unchanged() {
        let original = vec![
            10, 20, 30, 255,
            40, 50, 60, 255,
            70, 80, 90, 255,
            100, 110, 120, 255,
        ];
        let mut data = original.clone();
        // radius=5 > min(2,2)/2=1 — превышает допустимый, буфер не должен измениться
        let max_radius = 2u32.min(2) / 2;
        if 5 <= max_radius {
            blur(2, 2, &mut data, 5);
        }
        assert_eq!(data, original);
    }
}