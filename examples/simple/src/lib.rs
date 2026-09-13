#![cfg(target_arch = "wasm32")]

mod drawing;
pub use drawing::render;

use js_utils::{console_log, document, set_panic_hook};
use wasm_bindgen::{JsCast, prelude::wasm_bindgen};
use web_sys::{CanvasRenderingContext2d, HtmlCanvasElement};

#[wasm_bindgen(start)]
async fn start() {
    set_panic_hook();

    //let window = window();

    let canvas: HtmlCanvasElement = document()
        .get_element_by_id("canvas")
        .and_then(|element| element.dyn_into().ok())
        .expect("failed to get canvas element");

    let mut context: CanvasRenderingContext2d = canvas
        .get_context("2d")
        .ok()
        .flatten()
        .and_then(|context| context.dyn_into().ok())
        .expect("failed to get 2d context");

    render(&mut context);

    console_log!("Hello world!");
}
