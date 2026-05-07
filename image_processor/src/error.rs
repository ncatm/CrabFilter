use std::path::PathBuf;

use thiserror::Error;

#[derive(Debug, Error)]
pub enum AppError {
    #[error("входной файл не найден: {0}")]
    InputNotFound(PathBuf),
    #[error("файл параметров не найден: {0}")]
    ParamsNotFound(PathBuf),
    #[error("директория плагинов не найдена: {0}")]
    PluginDirNotFound(PathBuf),
    #[error("библиотека плагина не найдена: {0}")]
    PluginLibraryNotFound(PathBuf),
    #[error("не удалось загрузить библиотеку плагина: {0}")]
    PluginLoad(#[from] libloading::Error),
    #[error("в библиотеке плагина нет символа `process_image`: {0}")]
    PluginSymbol(String),
    #[error("ошибка чтения/записи файла: {0}")]
    Io(#[from] std::io::Error),
    #[error("ошибка обработки изображения: {0}")]
    Image(#[from] image::ImageError),
    #[error("некорректная строка параметров для FFI: {0}")]
    ParamsNul(#[from] std::ffi::NulError),
    #[error("размер буфера RGBA не совпадает с заявленными width/height")]
    RgbaBufferSize,
}

pub type Result<T> = std::result::Result<T, AppError>;
