pub mod error;
pub mod plugin_loader;

use std::path::Path;

use image::{ImageBuffer, RgbaImage};

use crate::error::{AppError, Result};
use crate::plugin_loader::run_plugin;

/// Загружает PNG, вызывает плагин, сохраняет PNG.
pub fn process_image_file(
    input: &Path,
    output: &Path,
    plugin_dir: &Path,
    plugin_name: &str,
    params: &str,
) -> Result<()> {
    if !input.is_file() {
        return Err(AppError::InputNotFound(input.to_path_buf()));
    }

    let img = image::open(input)?.to_rgba8();
    let (width, height) = img.dimensions();
    let mut buffer = img.into_raw();

    run_plugin(plugin_dir, plugin_name, width, height, &mut buffer, params)?;

    let out: RgbaImage = ImageBuffer::from_raw(width, height, buffer).ok_or(AppError::RgbaBufferSize)?;
    out.save_with_format(output, image::ImageFormat::Png)?;
    Ok(())
}
