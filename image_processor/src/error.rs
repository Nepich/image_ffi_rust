//! Типы ошибок приложения.
//!
//! [`AppError`] охватывает все возможные сбои: проблемы с файлами, декодированием
//! изображения, загрузкой плагина и FFI-вызовом.

use thiserror::Error;

#[derive(Debug, Error)]
pub enum AppError {
    #[error("File not found: {0}")]
    FileNotFound(String),
    #[error("Bad file: {0}")]
    BadFile(String),
    #[error("Permission denied: {0}")]
    PermissionDenied(String),
    #[error("Plugin load error: {0}")]
    PluginLoadError(String),
    #[error("Plugin process error: {0}")]
    PluginProcessError(String),
    #[error("Invalid plugin: {0}")]
    InvalidPlugin(String),
    #[error("Unknown plugin function: {0}")]
    UnknownPluginFunc(String),
}

impl From<image::ImageError> for AppError {
    fn from(e: image::ImageError) -> Self {
        AppError::BadFile(e.to_string())
    }
}

impl From<std::io::Error> for AppError {
    fn from(e: std::io::Error) -> Self {
        match e.kind() {
            std::io::ErrorKind::NotFound => AppError::FileNotFound(e.to_string()),
            std::io::ErrorKind::PermissionDenied => AppError::PermissionDenied(e.to_string()),
            _ => AppError::BadFile(e.to_string()),
        }
    }
}