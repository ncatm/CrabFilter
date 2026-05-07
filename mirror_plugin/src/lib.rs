//! Плагин зеркального отражения. Параметры — JSON: `{"horizontal": true, "vertical": false}`.

use std::ffi::{c_char, CStr};

use serde::Deserialize;

#[derive(Debug, Deserialize, Default)]
struct MirrorParams {
    #[serde(default)]
    horizontal: bool,
    #[serde(default)]
    vertical: bool,
}

fn parse_params(raw: *const c_char) -> MirrorParams {
    if raw.is_null() {
        return MirrorParams::default();
    }
    // SAFETY: контракт FFI — `params` указывает на нуль-терминированную строку на время вызова.
    let s = unsafe { CStr::from_ptr(raw) }.to_string_lossy();
    serde_json::from_str::<MirrorParams>(s.trim()).unwrap_or_default()
}

fn pixel_index(width: u32, x: u32, y: u32) -> usize {
    (y as usize * width as usize + x as usize) * 4
}

fn swap_pixels(buf: &mut [u8], width: u32, ax: u32, ay: u32, bx: u32, by: u32) {
    let ia = pixel_index(width, ax, ay);
    let ib = pixel_index(width, bx, by);
    let (lo, hi) = if ia < ib { (ia, ib) } else { (ib, ia) };
    let (left, right) = buf.split_at_mut(hi);
    left[lo..lo + 4].swap_with_slice(&mut right[..4]);
}

/// Отражение по горизонтали in-place (построчно).
fn flip_horizontal(buf: &mut [u8], width: u32, height: u32) {
    for y in 0..height {
        for x in 0..width / 2 {
            swap_pixels(buf, width, x, y, width - 1 - x, y);
        }
    }
}

/// Отражение по вертикали in-place.
fn flip_vertical(buf: &mut [u8], width: u32, height: u32) {
    for y in 0..height / 2 {
        for x in 0..width {
            swap_pixels(buf, width, x, y, x, height - 1 - y);
        }
    }
}

/// Основная логика (удобно тестировать без FFI).
pub fn apply_mirror(buf: &mut [u8], width: u32, height: u32, horizontal: bool, vertical: bool) {
    if width == 0 || height == 0 {
        return;
    }
    if horizontal {
        flip_horizontal(buf, width, height);
    }
    if vertical {
        flip_vertical(buf, width, height);
    }
}

/// C ABI: модифицирует `rgba_data` на месте.
#[no_mangle]
pub unsafe extern "C" fn process_image(
    width: u32,
    height: u32,
    rgba_data: *mut u8,
    params: *const c_char,
) {
    if rgba_data.is_null() || width == 0 || height == 0 {
        return;
    }
    let len = match (width as usize)
        .checked_mul(height as usize)
        .and_then(|n| n.checked_mul(4))
    {
        Some(n) => n,
        None => return,
    };
    let slice = std::slice::from_raw_parts_mut(rgba_data, len);
    let cfg = parse_params(params);
    apply_mirror(slice, width, height, cfg.horizontal, cfg.vertical);
}

#[cfg(test)]
mod tests {
    use super::*;

    fn rgba(r: u8, g: u8, b: u8, a: u8) -> [u8; 4] {
        [r, g, b, a]
    }

    #[test]
    fn horizontal_flip_2x1() {
        let mut buf = vec![
            rgba(1, 0, 0, 255),
            rgba(2, 0, 0, 255),
        ]
        .into_iter()
        .flatten()
        .collect::<Vec<_>>();
        apply_mirror(&mut buf, 2, 1, true, false);
        assert_eq!(&buf[..4], &[2, 0, 0, 255]);
        assert_eq!(&buf[4..8], &[1, 0, 0, 255]);
    }

    #[test]
    fn vertical_flip_1x2() {
        let mut buf = vec![
            rgba(1, 0, 0, 255),
            rgba(3, 0, 0, 255),
        ]
        .into_iter()
        .flatten()
        .collect::<Vec<_>>();
        apply_mirror(&mut buf, 1, 2, false, true);
        assert_eq!(&buf[..4], &[3, 0, 0, 255]);
        assert_eq!(&buf[4..8], &[1, 0, 0, 255]);
    }
}
