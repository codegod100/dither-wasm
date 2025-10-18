use csscolorparser::Color;
#[cfg(target_arch = "wasm32")]
use image::RgbaImage;
use image::{DynamicImage, GrayImage};
use nerd_font_symbols::fa::{FA_LIGHTBULB, FA_ROCKET, FA_USER_SECRET, FA_WAND_MAGIC};
use owo_colors::{DynColors, OwoColorize};
use std::str::FromStr;
#[cfg(target_arch = "wasm32")]
use wasm_bindgen::prelude::*;

#[derive(Debug)]
pub struct Foo {
    pub name: String,
    pub age: u32,
    pub special_ability: Option<String>,
    pub special_ability_color: Option<String>,
}

#[derive(Clone, Copy, Debug)]
pub struct DitherOptions {
    /// Gamma used to linearize before diffusion and reapply afterwards. Values > 1.0 recover midtone detail.
    pub gamma: f32,
    /// When true, alternates scan direction each row to reduce directional artifacts.
    pub serpentine: bool,
    /// Threshold in linear space used when binarizing each pixel. Larger values bias toward lighter output.
    pub threshold: f32,
    /// Scales the amount of error propagated to neighbors. Lower values smooth out noise at the cost of contrast.
    pub diffusion_strength: f32,
    /// Strength of the shadow lift applied before gamma correction. 0 leaves shadows untouched, 1 blends fully with sqrt curve.
    pub shadow_lift: f32,
}

impl Default for DitherOptions {
    fn default() -> Self {
        Self {
            gamma: 2.2,
            serpentine: true,
            threshold: 0.5,
            diffusion_strength: 1.0,
            shadow_lift: 0.0,
        }
    }
}

/// Applies Floyd–Steinberg dithering using the default `DitherOptions`.
pub fn floyd_steinberg_dither(image: &DynamicImage) -> GrayImage {
    floyd_steinberg_dither_with_options(image, DitherOptions::default())
}

/// Applies Floyd–Steinberg dithering with gamma-aware error diffusion and optional serpentine scanning.
pub fn floyd_steinberg_dither_with_options(
    image: &DynamicImage,
    options: DitherOptions,
) -> GrayImage {
    let gray = image.to_luma8();
    let width = gray.width() as usize;
    let height = gray.height() as usize;

    let gamma = options.gamma.max(0.01);
    let use_gamma = (gamma - 1.0).abs() > f32::EPSILON;
    let threshold = options.threshold.clamp(0.0, 1.0);
    let diffusion_strength = options.diffusion_strength.clamp(0.0, 1.0);
    let shadow_lift = options.shadow_lift.clamp(0.0, 1.0);

    let mut buffer: Vec<f32> = gray
        .into_raw()
        .into_iter()
        .map(|value| {
            let normalized = value as f32 / 255.0;
            let lifted = if shadow_lift > 0.0 {
                let eased = normalized.sqrt();
                normalized * (1.0 - shadow_lift) + eased * shadow_lift
            } else {
                normalized
            };
            if use_gamma {
                lifted.powf(gamma)
            } else {
                lifted
            }
        })
        .collect();

    for y in 0..height {
        let serpentine_enabled = options.serpentine && y % 2 == 1;
        if serpentine_enabled {
            for x in (0..width).rev() {
                let idx = y * width + x;
                let old_pixel = buffer[idx];
                let new_pixel = if old_pixel < threshold { 0.0 } else { 1.0 };
                let error = (old_pixel - new_pixel) * diffusion_strength;
                buffer[idx] = new_pixel;

                if x > 0 {
                    buffer[idx - 1] += error * 7.0 / 16.0;
                }
                if y + 1 < height {
                    let below = idx + width;
                    buffer[below] += error * 5.0 / 16.0;
                    if x + 1 < width {
                        buffer[below + 1] += error * 3.0 / 16.0;
                    }
                    if x > 0 {
                        buffer[below - 1] += error * 1.0 / 16.0;
                    }
                }
            }
        } else {
            for x in 0..width {
                let idx = y * width + x;
                let old_pixel = buffer[idx];
                let new_pixel = if old_pixel < threshold { 0.0 } else { 1.0 };
                let error = (old_pixel - new_pixel) * diffusion_strength;
                buffer[idx] = new_pixel;

                if x + 1 < width {
                    buffer[idx + 1] += error * 7.0 / 16.0;
                }
                if y + 1 < height {
                    let below = idx + width;
                    buffer[below] += error * 5.0 / 16.0;
                    if x > 0 {
                        buffer[below - 1] += error * 3.0 / 16.0;
                    }
                    if x + 1 < width {
                        buffer[below + 1] += error * 1.0 / 16.0;
                    }
                }
            }
        }
    }

    let inv_gamma = if use_gamma { 1.0 / gamma } else { 1.0 };
    let pixels: Vec<u8> = buffer
        .into_iter()
        .map(|value| {
            let clamped = value.clamp(0.0, 1.0);
            let corrected = if use_gamma {
                clamped.powf(inv_gamma)
            } else {
                clamped
            };
            (corrected * 255.0).round() as u8
        })
        .collect();

    GrayImage::from_vec(width as u32, height as u32, pixels)
        .expect("generated dithering buffer should match original dimensions")
}

#[cfg(target_arch = "wasm32")]
fn rgba_slice_to_dynamic_image(
    pixels: &[u8],
    width: u32,
    height: u32,
) -> Result<DynamicImage, JsValue> {
    let expected_len = (width as usize)
        .checked_mul(height as usize)
        .and_then(|px| px.checked_mul(4))
        .ok_or_else(|| JsValue::from_str("image dimensions overflow usize"))?;

    if pixels.len() != expected_len {
        return Err(JsValue::from_str(
            "input RGBA buffer length does not match width*height*4",
        ));
    }

    RgbaImage::from_raw(width, height, pixels.to_vec())
        .map(DynamicImage::ImageRgba8)
        .ok_or_else(|| JsValue::from_str("failed to create RGBA image from buffer"))
}

#[cfg(target_arch = "wasm32")]
fn dither_rgba_internal(
    pixels: &[u8],
    width: u32,
    height: u32,
    options: DitherOptions,
) -> Result<Vec<u8>, JsValue> {
    let image = rgba_slice_to_dynamic_image(pixels, width, height)?;
    let gray = floyd_steinberg_dither_with_options(&image, options);
    Ok(gray.into_raw())
}

#[cfg(target_arch = "wasm32")]
#[wasm_bindgen]
pub fn dither_rgba_default(pixels: &[u8], width: u32, height: u32) -> Result<Vec<u8>, JsValue> {
    dither_rgba_internal(pixels, width, height, DitherOptions::default())
}

#[cfg(target_arch = "wasm32")]
#[wasm_bindgen]
pub fn dither_rgba_with_options(
    pixels: &[u8],
    width: u32,
    height: u32,
    gamma: f32,
    threshold: f32,
    diffusion_strength: f32,
    shadow_lift: f32,
    serpentine: bool,
) -> Result<Vec<u8>, JsValue> {
    let mut options = DitherOptions::default();
    options.gamma = gamma;
    options.threshold = threshold;
    options.diffusion_strength = diffusion_strength;
    options.shadow_lift = shadow_lift;
    options.serpentine = serpentine;

    dither_rgba_internal(pixels, width, height, options)
}

pub fn print_foo(foo: &Foo) {
    let mut message = format!("{} is {} years old", foo.name, foo.age);
    if let Some(special_ability) = &foo.special_ability {
        message.push_str(&format!(
            " and has the special ability of {}",
            colored_ability(special_ability, foo.special_ability_color.as_deref())
        ));
    }
    println!("{}", message);
}

fn parse_color(color_name: &str) -> Option<DynColors> {
    Color::from_str(color_name).ok().and_then(|color| {
        let [r, g, b, a] = color.to_rgba8();
        if a == 0 {
            None
        } else {
            Some(DynColors::Rgb(r, g, b))
        }
    })
}

fn colored_ability(ability: &str, color_name: Option<&str>) -> String {
    let icon = match ability {
        // Nerd Font glyphs—ensure your terminal uses a Nerd Font for these to render
        "Flying" => FA_ROCKET,
        "Invisibility" => FA_USER_SECRET,
        "Telepathy" => FA_LIGHTBULB,
        _ => FA_WAND_MAGIC,
    };

    let label = format!("{} {}", ability, icon);
    color_name
        .and_then(parse_color)
        .map(|color| label.color(color).to_string())
        .unwrap_or(label)
}

#[cfg(test)]
mod tests {
    use super::{DitherOptions, floyd_steinberg_dither, floyd_steinberg_dither_with_options};
    use image::{DynamicImage, GrayImage, Luma};

    fn build_gradient_image() -> DynamicImage {
        let mut base = GrayImage::new(4, 4);
        for y in 0..base.height() {
            for x in 0..base.width() {
                let value = (x * 32 + y * 48) as u8;
                base.put_pixel(x, y, Luma([value]));
            }
        }
        DynamicImage::ImageLuma8(base)
    }

    #[test]
    fn default_dithering_only_emits_binary_pixels() {
        let image = build_gradient_image();
        let result = floyd_steinberg_dither(&image);

        assert_eq!(result.width(), 4);
        assert_eq!(result.height(), 4);

        for pixel in result.pixels() {
            assert!(pixel[0] == 0 || pixel[0] == 255);
        }
    }

    #[test]
    fn serpentine_gamma_variant_remains_binary() {
        let image = build_gradient_image();
        let options = DitherOptions {
            gamma: 1.6,
            serpentine: true,
            ..Default::default()
        };
        let result = floyd_steinberg_dither_with_options(&image, options);

        assert_eq!(result.width(), 4);
        assert_eq!(result.height(), 4);

        for pixel in result.pixels() {
            assert!(pixel[0] == 0 || pixel[0] == 255);
        }
    }

    #[test]
    fn reduced_diffusion_and_higher_threshold_remain_binary() {
        let image = build_gradient_image();
        let options = DitherOptions {
            diffusion_strength: 0.35,
            threshold: 0.6,
            ..Default::default()
        };
        let result = floyd_steinberg_dither_with_options(&image, options);

        assert_eq!(result.width(), 4);
        assert_eq!(result.height(), 4);

        for pixel in result.pixels() {
            assert!(pixel[0] == 0 || pixel[0] == 255);
        }
    }

    #[test]
    fn shadow_lift_variant_remains_binary() {
        let image = build_gradient_image();
        let options = DitherOptions {
            shadow_lift: 0.5,
            threshold: 0.55,
            ..Default::default()
        };
        let result = floyd_steinberg_dither_with_options(&image, options);

        for pixel in result.pixels() {
            assert!(pixel[0] == 0 || pixel[0] == 255);
        }
    }
}
