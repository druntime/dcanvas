use wasm_bindgen::JsValue;
use wasm_bindgen_futures::JsFuture;
use web_sys::{CanvasPattern, CanvasRenderingContext2d, HtmlImageElement};

pub type Pattern = CanvasPattern;

pub struct Assets {
    pub bricks: Pattern,
}

impl Assets {
    pub async fn load(context: &CanvasRenderingContext2d) -> Self {
        let image = load_image("bricks.png").await.unwrap();
        let bricks = context
            .create_pattern_with_html_image_element(&image, "repeat")
            .ok()
            .flatten()
            .expect("failed to create pattern");
        Assets { bricks }
    }
}

async fn load_image(src: &str) -> Result<HtmlImageElement, JsValue> {
    let image = HtmlImageElement::new()?;
    image.set_src(src);
    JsFuture::from(image.decode()).await?;
    Ok(image)
}
