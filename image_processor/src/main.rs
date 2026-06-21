//! # image_processor
//!
//! CLI-приложение для применения плагинов обработки изображений через FFI.
//!
//! ## Использование
//!
//! ```text
//! image_processor --input <INPUT> --output <OUTPUT> --plugin <PLUGIN> --params <PARAMS> [--plugin-path <PATH>]
//! ```
//!
//! ## Аргументы
//!
//! | Аргумент | Обязателен | Описание |
//! |----------|------------|---------|
//! | `--input` | да | Путь к исходному PNG-изображению |
//! | `--output` | да | Путь для сохранения результата (PNG) |
//! | `--plugin` | да | Имя плагина без префикса и расширения (например, `mirror`) |
//! | `--params` | да | Путь к текстовому файлу с параметрами обработки |
//! | `--plugin-path` | нет | Директория с `.so`/`.dylib`/`.dll` (по умолчанию `target/debug`) |
//!
//! ## Примеры
//!
//! ```bash
//! # Зеркальный разворот
//! cargo run -p image_processor -- \
//!   --input input.png --output out_mirror.png \
//!   --plugin mirror --params params/mirror.txt
//!
//! # Размытие
//! cargo run -p image_processor -- \
//!   --input input.png --output out_blur.png \
//!   --plugin blur --params params/blur.txt
//! ```
//!
//! ## Архитектура
//!
//! Приложение загружает изображение через крейт [`image`], конвертирует его в формат RGBA8,
//! затем передаёт плоский буфер пикселей плагину через C FFI. Плагин модифицирует буфер
//! на месте. После возврата из плагина изображение сохраняется в PNG.
//!
//! Имя файла библиотеки конструируется по правилам ОС:
//! `lib{name}_plugin.so` (Linux) / `lib{name}_plugin.dylib` (macOS) / `{name}_plugin.dll` (Windows).

mod plugin_loader;
mod error;

use clap::Parser;
use error::AppError;
use image::ImageReader;

#[derive(Parser)]
struct Args {
    /// Input image file path
    #[clap(long)]
    input: String,
    /// Output image file path
    #[clap(long)]
    output: String,
    /// Plugin name (e.g. "mirror" or "blur")
    #[clap(long)]
    plugin: String,
    /// Plugin parameters (e.g. "horizontal=true,vertical=false")
    #[clap(long)]
    params: String,
    /// Path to the directory containing the plugin libraries
    #[clap(long, default_value = "target/debug")]
    plugin_path: String,
}

fn main() -> Result<(), AppError> {
    let args = Args::parse();
    if args.plugin.is_empty() {
        return Err(AppError::InvalidPlugin("Plugin must be specified".to_string()));
    }
    let mut buf = ImageReader::open(&args.input)?
    .decode()?
    .to_rgba8();
    let params = std::fs::read_to_string(&args.params)?.trim().to_string();
    plugin_loader::load_and_run_plugin(
        buf.width(),
        buf.height(),
        buf.as_mut(),
        &args.plugin_path,
        &args.plugin,
        &params,
    )?;
    buf.save_with_format(format!("{}.png", &args.output), image::ImageFormat::Png)?;
    Ok(())
}
