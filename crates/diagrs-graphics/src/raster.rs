use crate::{ExportError, ExportOptions, Scene};

pub trait Rasterizer {
    fn rasterize(&self, scene: &Scene, options: &ExportOptions<'_>) -> Result<Pixels, ExportError>;
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum PixelFormat {
    Rgba8,
    Bgra8,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Alpha {
    Straight,
    Premultiplied,
}

pub struct Pixels {
    pub width: u32,
    pub height: u32,
    pub stride: usize,
    pub format: PixelFormat,
    pub alpha: Alpha,
    pub bytes: Vec<u8>,
}
