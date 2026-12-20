use std::{mem::forget, rc::Rc};

use dcanvas::{backend::html::load_font, text::font};
use js_utils::{closure, document, set_panic_hook, window};
use wasm_bindgen::JsCast;
use web_sys::{js_sys::Array, CanvasRenderingContext2d, HtmlCanvasElement, ResizeObserver};

use crate::{render, Assets};

pub async fn run() {
    set_panic_hook();

    let document = document();

    let wrapper = document
        .get_element_by_id("wrapper")
        .expect("no #wrapper element");

    load_font(
        include_bytes!("../Inter_18pt-Light.ttf"),
        "Inter",
        None,
        Some(font::Weight::Number(300)),
    )
    .await
    .expect("failed to load font");
    load_font(
        include_bytes!("../Inter_18pt-Bold.ttf"),
        "Inter",
        None,
        Some(font::Weight::Bold),
    )
    .await
    .expect("failed to load font");

    let canvas: HtmlCanvasElement = document
        .get_element_by_id("canvas")
        .and_then(|element| element.dyn_into().ok())
        .expect("failed to get canvas element");

    let mut context: CanvasRenderingContext2d = canvas
        .get_context("2d")
        .ok()
        .flatten()
        .and_then(|context| context.dyn_into().ok())
        .expect("failed to get 2d context");

    let assets = Rc::new(Assets::load(&context).await);

    let mut update_size = move || {
        let dpr = window().device_pixel_ratio();
        let width = (canvas.client_width() as f64 * dpr) as u32;
        let height = (canvas.client_height() as f64 * dpr) as u32;
        canvas.set_width(width);
        canvas.set_height(height);
        render(&mut context, &assets).expect("failed to render");
    };

    let mut update_size_clone = update_size.clone();
    let resize_closure = closure!(move |_entries: Array| {
        update_size_clone();
    });
    let resize_observer = ResizeObserver::new(resize_closure.as_ref().unchecked_ref()).unwrap();
    resize_observer.observe(&wrapper);
    forget(resize_closure);

    update_size();
}
