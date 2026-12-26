//! Bakes Sydney into the `assets/sydney.bin` that `lightrender::model`
//! reads: its layout is described there.
//!
//! cargo run --release -p cityart --example bake -- crates/cityart/assets/sydney.bin

use std::error::Error;
use std::path::PathBuf;

use glam::Vec3;
use lightrender::Material;

mod skyline;
mod sydney;

/// Every layer's side.
const LAYER: u32 = 512;

type Result<T> = std::result::Result<T, Box<dyn Error>>;

fn main() -> Result<()> {
    let out = std::env::args_os()
        .nth(1)
        .map(PathBuf::from)
        .ok_or("usage: bake OUT.bin")?;
    let bytes = bake()?;
    std::fs::write(&out, &bytes)?;
    println!("{}: {} KiB", out.display(), bytes.len() / 1024);
    Ok(())
}

fn bake() -> Result<Vec<u8>> {
    let mut layers = Layers::default();
    let models = [sydney::land(&mut layers)?, sydney::shell(&mut layers)?];
    let models: Vec<_> = cityart::MODELS.into_iter().zip(models).collect();
    let mut bytes = Vec::new();
    bytes.extend(b"LSPR");
    bytes.extend(1u32.to_le_bytes());
    bytes.extend(u16::try_from(LAYER)?.to_le_bytes());
    bytes.push(u8::try_from(layers.images.len())?);
    for image in &layers.images {
        let png = image.png()?;
        bytes.extend(u32::try_from(png.len())?.to_le_bytes());
        bytes.extend(png);
    }
    bytes.push(u8::try_from(models.len())?);
    for (name, model) in &models {
        bytes.push(u8::try_from(name.len())?);
        bytes.extend(name.as_bytes());
        bytes.extend(u32::try_from(model.vertices.len())?.to_le_bytes());
        for v in &model.vertices {
            for c in v.position {
                bytes.extend(c.to_le_bytes());
            }
            bytes.extend(v.normal.map(|c| c as u8));
            for c in v.uv {
                bytes.extend(c.to_le_bytes());
            }
            bytes.extend([v.layer, v.shade, v.material as u8, 0]);
        }
        bytes.extend(u32::try_from(model.indices.len())?.to_le_bytes());
        for i in &model.indices {
            bytes.extend(i.to_le_bytes());
        }
    }
    Ok(bytes)
}

#[derive(Clone, Copy)]
struct Vertex {
    position: [f32; 3],
    normal: [i8; 4],
    uv: [f32; 2],
    layer: u8,
    shade: u8,
    material: Material,
}

/// `n` as the format stores a normal.
fn snorm(n: Vec3) -> [i8; 4] {
    let c = |c: f32| (c * 127.0).round().clamp(-127.0, 127.0) as i8;
    [c(n.x), c(n.y), c(n.z), 0]
}

struct Model {
    vertices: Vec<Vertex>,
    indices: Vec<u16>,
}

/// The texture array's layers.
#[derive(Default)]
struct Layers {
    images: Vec<Rgba>,
}

/// An sRGB image, four bytes a texel.
struct Rgba {
    width: u32,
    height: u32,
    pixels: Vec<u8>,
}

impl Rgba {
    fn png(&self) -> Result<Vec<u8>> {
        let mut out = Vec::new();
        let mut encoder = png::Encoder::new(&mut out, self.width, self.height);
        encoder.set_color(png::ColorType::Rgba);
        encoder.set_depth(png::BitDepth::Eight);
        encoder.set_compression(png::Compression::High);
        let mut writer = encoder.write_header()?;
        writer.write_image_data(&self.pixels)?;
        writer.finish()?;
        Ok(out)
    }
}

fn to_linear(c: u8) -> f32 {
    let c = f32::from(c) / 255.0;
    if c <= 0.04045 {
        c / 12.92
    } else {
        ((c + 0.055) / 1.055).powf(2.4)
    }
}

fn to_srgb(c: f32) -> u8 {
    let c = c.clamp(0.0, 1.0);
    let s = if c <= 0.003_130_8 {
        c * 12.92
    } else {
        1.055 * c.powf(1.0 / 2.4) - 0.055
    };
    (s * 255.0).round() as u8
}

/// `image` scaled to `size` square, each texel the average of the area it
/// covers: colour in linear light, weighted by alpha, so the clear texels
/// around a leaf don't tint its edge.
fn resample(image: &Rgba, size: u32) -> Rgba {
    let mut pixels = Vec::with_capacity((size * size * 4) as usize);
    for y in 0..size {
        let y0 = y * image.height / size;
        let y1 = ((y + 1) * image.height / size).max(y0 + 1);
        for x in 0..size {
            let x0 = x * image.width / size;
            let x1 = ((x + 1) * image.width / size).max(x0 + 1);
            let (mut rgb, mut alpha, mut n) = ([0.0f32; 3], 0.0f32, 0.0f32);
            for sy in y0..y1.min(image.height) {
                for sx in x0..x1.min(image.width) {
                    let i = ((sy * image.width + sx) * 4) as usize;
                    let a = f32::from(image.pixels[i + 3]) / 255.0;
                    for (c, sum) in rgb.iter_mut().enumerate() {
                        *sum += to_linear(image.pixels[i + c]) * a;
                    }
                    alpha += a;
                    n += 1.0;
                }
            }
            let a = alpha / n.max(1.0);
            let w = alpha.max(1e-6);
            pixels.extend([
                to_srgb(rgb[0] / w),
                to_srgb(rgb[1] / w),
                to_srgb(rgb[2] / w),
                (a * 255.0).round() as u8,
            ]);
        }
    }
    Rgba {
        width: size,
        height: size,
        pixels,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_committed_model_is_what_the_map_bakes_to() {
        assert!(
            bake().expect("bakes") == cityart::SYDNEY,
            "run `just props`"
        );
    }
}
