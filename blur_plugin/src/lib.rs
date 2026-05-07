//! Плагин размытия. Параметры — JSON: `{"radius": 2, "iterations": 1}`.
//! Вес пикселя обратно пропорционален расстоянию до центра окна.

use std::ffi::{c_char, CStr};

use serde::Deserialize;

const CHANNELS: usize = 4;

#[derive(Debug, Deserialize)]
struct BlurParams {
    #[serde(default = "default_radius")]
    radius: u32,
    #[serde(default = "default_iterations")]
    iterations: u32,
}

fn default_radius() -> u32 {
    1
}

fn default_iterations() -> u32 {
    1
}

impl Default for BlurParams {
    fn default() -> Self {
        Self {
            radius: default_radius(),
            iterations: default_iterations(),
        }
    }
}

fn parse_params(raw: *const c_char) -> BlurParams {
    if raw.is_null() {
        return BlurParams::default();
    }
    let s = unsafe { CStr::from_ptr(raw) }.to_string_lossy();
    serde_json::from_str::<BlurParams>(s.trim()).unwrap_or_default()
}

fn clamp_add(i: i32, d: i32, max: u32) -> u32 {
    let m = max.saturating_sub(1) as i32;
    (i + d).clamp(0, m) as u32
}

/// Одна итерация взвешенного усреднения по квадратному окну `radius`.
pub fn blur_pass(buf: &[u8], out: &mut [u8], width: u32, height: u32, radius: u32) {
    let w = width as usize;
    let h = height as usize;
    let r = radius as i32;

    for y in 0..h {
        for x in 0..w {
            let mut acc = [0f64; CHANNELS];
            let mut wsum = 0f64;

            for dy in -r..=r {
                for dx in -r..=r {
                    let nx = clamp_add(x as i32, dx, width);
                    let ny = clamp_add(y as i32, dy, height);
                    let dist = ((dx * dx + dy * dy) as f64).sqrt();
                    let weight = 1.0 / (1.0 + dist);
                    let idx = (ny as usize * w + nx as usize) * CHANNELS;
                    for c in 0..CHANNELS {
                        acc[c] += buf[idx + c] as f64 * weight;
                    }
                    wsum += weight;
                }
            }

            let base = (y * w + x) * CHANNELS;
            for c in 0..CHANNELS {
                out[base + c] = (acc[c] / wsum).round().clamp(0.0, 255.0) as u8;
            }
        }
    }
}

/// Несколько итераций размытия; результат остаётся в `buf`.
pub fn apply_blur(buf: &mut [u8], width: u32, height: u32, radius: u32, iterations: u32) {
    if width == 0 || height == 0 || buf.is_empty() {
        return;
    }
    let expected = (width as usize) * (height as usize) * CHANNELS;
    if buf.len() != expected {
        return;
    }

    let iters = iterations.max(1) as usize;
    let r = radius.max(1);
    let mut tmp = vec![0u8; expected];

    for i in 0..iters {
        if i % 2 == 0 {
            blur_pass(buf, &mut tmp, width, height, r);
        } else {
            blur_pass(&tmp, buf, width, height, r);
        }
    }

    if iters % 2 == 1 {
        buf.copy_from_slice(&tmp);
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
    apply_blur(
        slice,
        width,
        height,
        cfg.radius.max(1),
        cfg.iterations.max(1),
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn blur_uniform_plane_stays_uniform() {
        let mut buf = vec![10u8, 20u8, 30u8, 255u8];
        apply_blur(&mut buf, 1, 1, 2, 3);
        assert_eq!(buf, vec![10, 20, 30, 255]);
    }

    #[test]
    fn blur_two_pixels_mixes() {
        // 2x1: сильное размытие сглаживает разницу.
        let mut buf = vec![
            0u8, 0u8, 0u8, 255u8, 100u8, 0u8, 0u8, 255u8,
        ];
        apply_blur(&mut buf, 2, 1, 2, 1);
        assert!(buf[0] > 0);
        assert!(buf[4] < 100);
    }
}
