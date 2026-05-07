//! Инверсия каналов. Параметры — JSON: `{"invert_alpha": false}` (по умолчанию инвертируются только RGB).

use std::ffi::{c_char, CStr};

use serde::Deserialize;

const CHANNELS: usize = 4;

#[derive(Debug, Deserialize)]
struct InvertParams {
    /// Если `true`, инвертируется и альфа; иначе только RGB.
    #[serde(default)]
    invert_alpha: bool,
}

impl Default for InvertParams {
    fn default() -> Self {
        Self {
            invert_alpha: false,
        }
    }
}

fn parse_params(raw: *const c_char) -> InvertParams {
    if raw.is_null() {
        return InvertParams::default();
    }
    let s = unsafe { CStr::from_ptr(raw) }.to_string_lossy();
    serde_json::from_str::<InvertParams>(s.trim()).unwrap_or_default()
}

/// Инверсия: `255 - value` для выбранных каналов.
pub fn apply_invert(buf: &mut [u8], invert_alpha: bool) {
    let step = CHANNELS;
    for chunk in buf.chunks_exact_mut(step) {
        chunk[0] = 255 - chunk[0];
        chunk[1] = 255 - chunk[1];
        chunk[2] = 255 - chunk[2];
        if invert_alpha {
            chunk[3] = 255 - chunk[3];
        }
    }
}

#[no_mangle]
pub unsafe extern "C" fn process_image(
    width: u32,
    height: u32,
    rgba_data: *mut u8,
    params: *const c_char,
) {
    if rgba_data.is_null() {
        return;
    }
    let len = match (width as usize)
        .checked_mul(height as usize)
        .and_then(|n| n.checked_mul(CHANNELS))
    {
        Some(n) if n > 0 => n,
        _ => return,
    };
    let slice = std::slice::from_raw_parts_mut(rgba_data, len);
    let cfg = parse_params(params);
    apply_invert(slice, cfg.invert_alpha);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn invert_rgb_keeps_alpha() {
        let mut buf = vec![0u8, 128, 255, 200];
        apply_invert(&mut buf, false);
        assert_eq!(buf, vec![255, 127, 0, 200]);
    }

    #[test]
    fn invert_rgb_and_alpha() {
        let mut buf = vec![10u8, 20, 30, 40];
        apply_invert(&mut buf, true);
        assert_eq!(buf, vec![245, 235, 225, 215]);
    }
}
