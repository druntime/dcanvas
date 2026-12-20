#[cfg(target_arch = "wasm32")]
pub mod browser;

mod assets;
pub use assets::Assets;
mod drawing;
pub use drawing::render;

#[cfg(target_arch = "wasm32")]
use wasm_bindgen::prelude::wasm_bindgen;

#[cfg(target_arch = "wasm32")]
#[wasm_bindgen(start)]
async fn start() {
    browser::run().await;
}
