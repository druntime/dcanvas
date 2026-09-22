use std::mem::forget;

use js_utils::{closure, document, set_panic_hook, window};
use wasm_bindgen::JsCast;
use web_sys::{js_sys::Array, CanvasRenderingContext2d, HtmlCanvasElement, ResizeObserver};

use crate::render;

pub fn run() {
    set_panic_hook();

    let document = document();

    let wrapper = document
        .get_element_by_id("wrapper")
        .expect("no #wrapper element");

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

    let mut update_size = move || {
        let dpr = window().device_pixel_ratio();
        let width = (canvas.client_width() as f64 * dpr) as u32;
        let height = (canvas.client_height() as f64 * dpr) as u32;
        canvas.set_width(width);
        canvas.set_height(height);
        render(&mut context).expect("failed to render");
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
