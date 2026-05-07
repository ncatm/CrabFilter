use std::fs;
use std::path::PathBuf;

use clap::Parser;
use image_processor::error::AppError;
use image_processor::process_image_file;

#[derive(Parser, Debug)]
#[command(name = "image_processor")]
#[command(about = "Обработка PNG через динамически загружаемые плагины (FFI).")]
struct Args {
    /// Путь к исходному PNG.
    #[arg(long, short = 'i', value_name = "PATH")]
    input: PathBuf,
    /// Путь для сохранения результата (PNG).
    #[arg(long, short = 'o', value_name = "PATH")]
    output: PathBuf,
    /// Имя плагина без расширения (как в имени .so / .dylib / .dll).
    #[arg(long, short = 'p', value_name = "NAME")]
    plugin: String,
    /// Файл с параметрами плагина (например JSON).
    #[arg(long, short = 'f', value_name = "PATH")]
    params: PathBuf,
    /// Каталог с собранными плагинами.
    #[arg(long = "plugin-path", value_name = "DIR", default_value = "target/debug")]
    plugin_path: PathBuf,
}

fn main() -> std::process::ExitCode {
    let args = Args::parse();

    if !args.params.is_file() {
        eprintln!("{}", AppError::ParamsNotFound(args.params.clone()));
        return std::process::ExitCode::from(1);
    }

    let params_text = match fs::read_to_string(&args.params) {
        Ok(s) => s,
        Err(e) => {
            eprintln!("Не удалось прочитать файл параметров: {e}");
            return std::process::ExitCode::from(1);
        }
    };

    match process_image_file(
        &args.input,
        &args.output,
        &args.plugin_path,
        &args.plugin,
        params_text.trim(),
    ) {
        Ok(()) => std::process::ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("{e}");
            std::process::ExitCode::from(1)
        }
    }
}
