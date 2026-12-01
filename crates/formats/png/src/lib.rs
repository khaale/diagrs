//! PNG export using an independently selectable raster backend.

use diagrs_graphics::{
    Alpha, Artifact, ExportError, ExportOptions, Exporter, PixelFormat, Pixels, Rasterizer, Scene,
};

pub struct Png<R> {
    rasterizer: R,
}

impl<R: Rasterizer> Png<R> {
    pub fn new(rasterizer: R) -> Self {
        Self { rasterizer }
    }
}

impl<R: Rasterizer> Exporter for Png<R> {
    fn export(&self, scene: &Scene, options: &ExportOptions<'_>) -> Result<Artifact, ExportError> {
        options.validate()?;
        let pixels = self.rasterizer.rasterize(scene, options)?;
        let bytes = encode(&pixels)?;
        Ok(Artifact {
            media_type: "image/png".into(),
            bytes,
        })
    }
}

fn encode(pixels: &Pixels) -> Result<Vec<u8>, ExportError> {
    let row_len = (pixels.width as usize)
        .checked_mul(4)
        .filter(|&len| len > 0 && len <= pixels.stride)
        .ok_or_else(|| ExportError("Invalid raster width or stride".into()))?;
    let height = pixels.height as usize;
    let used = height
        .checked_sub(1)
        .and_then(|last| last.checked_mul(pixels.stride))
        .and_then(|offset| offset.checked_add(row_len))
        .filter(|&needed| needed <= pixels.bytes.len())
        .ok_or_else(|| ExportError("Raster buffer is too short or has invalid height".into()))?;

    let mut bytes = Vec::new();
    let mut encoder = png::Encoder::new(&mut bytes, pixels.width, pixels.height);
    encoder.set_color(png::ColorType::Rgba);
    encoder.set_depth(png::BitDepth::Eight);
    let mut writer = encoder.write_header().map_err(png_error)?;
    let mut stream = writer.stream_writer().map_err(png_error)?;
    let mut converted = Vec::new();
    for row in pixels.bytes[..used].chunks(pixels.stride) {
        use std::io::Write;
        let row = &row[..row_len];
        let row = if pixels.format == PixelFormat::Rgba8 && pixels.alpha == Alpha::Straight {
            row
        } else {
            converted.clear();
            for pixel in row.chunks_exact(4) {
                let [mut r, g, mut b, a] = <[u8; 4]>::try_from(pixel).unwrap();
                if pixels.format == PixelFormat::Bgra8 {
                    std::mem::swap(&mut r, &mut b);
                }
                if pixels.alpha == Alpha::Premultiplied {
                    let straight = |value: u8| {
                        if a == 0 {
                            0
                        } else {
                            let a = u32::from(a);
                            ((u32::from(value) * 255 + a / 2) / a).min(255) as u8
                        }
                    };
                    converted.extend([straight(r), straight(g), straight(b), a]);
                } else {
                    converted.extend([r, g, b, a]);
                }
            }
            &converted
        };
        stream
            .write_all(row)
            .map_err(|error| ExportError(error.to_string()))?;
    }
    stream.finish().map_err(png_error)?;
    writer.finish().map_err(png_error)?;
    Ok(bytes)
}

fn png_error(error: png::EncodingError) -> ExportError {
    ExportError(error.to_string())
}

#[cfg(feature = "svg-rasterizer")]
pub struct SvgRasterizer;

#[cfg(feature = "svg-rasterizer")]
impl Default for Png<SvgRasterizer> {
    fn default() -> Self {
        Self::new(SvgRasterizer)
    }
}

#[cfg(feature = "svg-rasterizer")]
impl Rasterizer for SvgRasterizer {
    fn rasterize(&self, scene: &Scene, options: &ExportOptions<'_>) -> Result<Pixels, ExportError> {
        use resvg::{tiny_skia, usvg};

        const MAX_RASTER_BYTES: u64 = 128 * 1024 * 1024;
        options.validate()?;
        let width = (scene.size.width * options.scale).ceil();
        let height = (scene.size.height * options.scale).ceil();
        if [width, height]
            .iter()
            .any(|side| !side.is_finite() || *side < 1.0 || *side > f64::from(u32::MAX))
        {
            return Err(ExportError(
                "PNG dimensions exceed the rasterizer range".into(),
            ));
        }
        let (width, height) = (width as u32, height as u32);
        let raster_bytes = u64::from(width)
            .checked_mul(u64::from(height))
            .and_then(|pixels| pixels.checked_mul(4));
        if raster_bytes.is_none_or(|bytes| bytes > MAX_RASTER_BYTES) {
            return Err(ExportError("PNG exceeds the 128 MiB raster limit".into()));
        }
        let svg = diagrs_svg::Svg.export(scene, options)?;
        let tree = usvg::Tree::from_data(&svg.bytes, &usvg::Options::default())
            .map_err(|error| ExportError(error.to_string()))?;
        let mut pixmap = tiny_skia::Pixmap::new(width, height)
            .ok_or_else(|| ExportError("Invalid PNG raster dimensions".into()))?;
        resvg::render(
            &tree,
            tiny_skia::Transform::identity(),
            &mut pixmap.as_mut(),
        );
        Ok(Pixels {
            width,
            height,
            stride: width as usize * 4,
            format: PixelFormat::Rgba8,
            alpha: Alpha::Premultiplied,
            bytes: pixmap.take(),
        })
    }
}

#[cfg(all(test, feature = "svg-rasterizer"))]
mod tests {
    use super::*;
    use diagrs_graphics::Size;

    #[test]
    fn rejects_large_raster_before_allocating_pixels() {
        let scene = Scene {
            size: Size {
                width: 8192.0,
                height: 8192.0,
            },
            ..Scene::default()
        };
        let error = SvgRasterizer
            .rasterize(&scene, &ExportOptions::default())
            .err()
            .unwrap();
        assert_eq!(error.0, "PNG exceeds the 128 MiB raster limit");
    }
}
