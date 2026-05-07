# CrabFilter — обработка PNG через плагины (FFI)

Workspace: бинарник `image_processor` и плагины `mirror`, `blur`, `invert` (все как `cdylib`).

## Сборка

```bash
cargo build --workspace
```

Бинарник: `target/debug/image_processor`  
Плагины: `libmirror`, `libblur`, `libinvert` с соответствующим суффиксом ОС (`.dylib` / `.so` / `.dll`).

## Запуск

Одна и та же форма команды (порядок флагов не важен для `clap`, в документации везде так):

```text
./target/debug/image_processor \
  --input image.png \
  --output <результат.png> \
  --plugin <mirror|blur|invert> \
  --params <параметры.json> \
  --plugin-path target/debug
```

Короткие флаги: `-i`, `-o`, `-p`, `-f` вместо `--input`, `--output`, `--plugin`, `--params`.  
`--plugin-path` по умолчанию `target/debug`, флаг можно опустить.

## Примеры использования

Запуск из корня репозитория после `cargo build --workspace`. Подставьте свои пути к PNG и к JSON.

**Справка по флагам**

```bash
./target/debug/image_processor --help
```

**Через `cargo run`** (удобно, если бинарник не в `./target/debug`)

```bash
cargo run -p image_processor -- \
  --input image.png \
  --output out_mirror.png \
  --plugin mirror \
  --params mirror.json
```

**Короткие флаги** (то же, что длинные)

```bash
./target/debug/image_processor \
  -i image.png \
  -o out_blur.png \
  -p blur \
  -f blur.json
```

**Явный каталог плагинов** (релиз-сборка или нестандартный путь)

```bash
./target/debug/image_processor \
  -i image.png \
  -o out_invert.png \
  -p invert \
  -f invert.json \
  --plugin-path target/release
```

**Абсолютные пути** к файлам

```bash
./target/debug/image_processor \
  -i /path/to/photo.png \
  -o /path/to/result.png \
  -p mirror \
  -f /path/to/mirror.json
```

**Параметры в одну строку** (без переносов)

```bash
./target/debug/image_processor -i image.png -o out_mirror.png -p mirror -f mirror.json
```

Если JSON лежит рядом с картинкой, достаточно имён файлов, как в примерах выше.

## Параметры по плагинам

Ниже — пример содержимого файла для `--params` / `-f` и полная команда с длинными флагами.

### Зеркало

Файл параметров (JSON), например `mirror.json`:

```json
{"horizontal": true, "vertical": false}
```

```bash
./target/debug/image_processor \
  --input image.png \
  --output out_mirror.png \
  --plugin mirror \
  --params mirror.json \
  --plugin-path target/debug
```

### Размытие

`blur.json`:

```json
{"radius": 2, "iterations": 2}
```

```bash
./target/debug/image_processor \
  --input image.png \
  --output out_blur.png \
  --plugin blur \
  --params blur.json \
  --plugin-path target/debug
```

### Инверсия цветов

`invert.json` — инвертируются R, G, B; альфа по умолчанию не трогается:

```json
{"invert_alpha": false}
```

Чтобы инвертировать и альфу, укажите `"invert_alpha": true`. Пустой файл или `{}` — только RGB.

```bash
./target/debug/image_processor \
  --input image.png \
  --output out_invert.png \
  --plugin invert \
  --params invert.json \
  --plugin-path target/debug
```

Пустой или невалидный JSON даёт значения по умолчанию: для зеркала — без отражения, для размытия — `radius: 1`, `iterations: 1`, для инверсии — только RGB.

## Тесты

```bash
cargo test --workspace
```

## Контракт плагина (C ABI)

```c
void process_image(uint32_t width, uint32_t height, uint8_t* rgba_data, const char* params);
```

Плагин изменяет буфер RGBA на месте; строка `params` нуль-терминирована и валидна только на время вызова.
