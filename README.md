# CrabFilter — обработка PNG через плагины (FFI)

Workspace: бинарник `image_processor` и два плагина (`mirror`, `blur`), собираемые как `cdylib`.

## Сборка

```bash
cargo build --workspace
```

Бинарник: `target/debug/image_processor`  
Плагины: `target/debug/libmirror.dylib` (macOS), `libmirror.so` (Linux), `mirror.dll` (Windows) и аналогично для `blur`.

## Запуск

Обязательные позиционные аргументы: `input`, `output`, `plugin`, `params`.  
Каталог с плагинами — флаг `--plugin-path` (по умолчанию `target/debug`).

### Зеркало

Файл параметров (JSON), например `mirror.json`:

```json
{"horizontal": true, "vertical": false}
```

```bash
./target/debug/image_processor \
  input.png output.png mirror mirror.json \
  --plugin-path target/debug
```

### Размытие

`blur.json`:

```json
{"radius": 2, "iterations": 2}
```

```bash
./target/debug/image_processor \
  input.png blurred.png blur blur.json \
  --plugin-path target/debug
```

Пустой или невалидный JSON даёт значения по умолчанию: для зеркала — без отражения, для размытия — `radius: 1`, `iterations: 1`.

## Тесты

```bash
cargo test --workspace
```

## Контракт плагина (C ABI)

```c
void process_image(uint32_t width, uint32_t height, uint8_t* rgba_data, const char* params);
```

Плагин изменяет буфер RGBA на месте; строка `params` нуль-терминирована и валидна только на время вызова.
