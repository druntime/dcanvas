# dcanvas

[![Test Status](https://github.com/druntime/dcanvas/actions/workflows/rust.yml/badge.svg)](https://github.com/druntime/dcanvas/actions)
[![Crate](https://img.shields.io/crates/v/dcanvas.svg)](https://crates.io/crates/canvas)
[![API](https://docs.rs/dcanvas/badge.svg)](https://docs.rs/dcanvas)

https://crates.io/crates/dcanvas

[![ko-fi](https://ko-fi.com/img/githubbutton_sm.svg)](https://ko-fi.com/O5O31JYZ4)

`dcanvas` is a small Rust crate that defines a unified canvas interface for multiple rendering backends.
The API is intentionally modeled after the [HTML Canvas 2D API](https://developer.mozilla.org/docs/Web/API/Canvas_API).

## Purpose

The goal of this crate is to allow generic drawing code to target a shared `Canvas` trait.
This makes it easier to support both web-based rendering via [`web_sys::CanvasRenderingContext2d`](https://docs.rs/web-sys/latest/web_sys/struct.CanvasRenderingContext2d.html) and native rendering via libraries like [`vello`](https://docs.rs/vello/latest/vello/struct.Scene.html).

## Usage

Add `dcanvas` as a dependency:

```toml
[dependencies]
dcanvas = "*"
```

Use the shared `Canvas` trait in application code:

```rust
use dcanvas::{
    text::{Alignment, Font},
    Canvas,
};

fn draw<C: Canvas>(canvas: &mut C) {
    canvas.clear();
    canvas.set_fill_style((0.1, 0.6, 0.8, 1.0).into());
    canvas.begin_path();
    canvas.rectangle(10.0, 10.0, 200.0, 100.0);
    canvas.fill();

    canvas.set_font(Font {
        family: "Arial".to_string(),
        size: 24.0,
        ..Default::default()
    });
    canvas.set_text_alignment(Alignment::Center);
    canvas.fill_text("Hello dcanvas", 110.0, 60.0);
}
```

## Backends

`dcanvas` currently provides two backends (enabled by default):

### HTML canvas

The `html` feature implements `Canvas` directly for [`web_sys::CanvasRenderingContext2d`](https://docs.rs/web-sys/latest/web_sys/struct.CanvasRenderingContext2d.html).

### Vello

The `vello` feature provides a native implementation that wraps a [`vello::Scene`](https://docs.rs/vello/latest/vello/struct.Scene.html) and exposes the same `Canvas` trait.
