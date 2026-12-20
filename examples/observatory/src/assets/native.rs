use image::ImageError;
use vello::peniko::{Blob, ImageAlphaType, ImageData, ImageFormat};

pub type Pattern = dcanvas::backend::vello::Pattern;

pub struct Assets {
    pub bricks: Pattern,
}

impl Assets {
    pub fn load() -> Self {
        let image_bytes = include_bytes!("../../bricks.png");
        let image_data = image_data_from_png(image_bytes).expect("failed to load bricks.png");
        let bricks = Pattern::new(image_data);
        Assets { bricks }
    }
}

fn image_data_from_png(bytes: &[u8]) -> Result<ImageData, ImageError> {
    let img = image::load_from_memory_with_format(bytes, image::ImageFormat::Png)?.into_rgba8();
    let (width, height) = img.dimensions();

    Ok(ImageData {
        data: Blob::from(img.into_raw()),
        format: ImageFormat::Rgba8,
        alpha_type: ImageAlphaType::Alpha,
        width,
        height,
    })
}
