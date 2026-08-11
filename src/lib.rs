#![warn(missing_docs)]
#![cfg_attr(docsrs, feature(doc_cfg))]

//! dcanvas provides a unified canvas rendering interface for multiple backends.
//!
//! The crate is intentionally modeled after the [HTML Canvas 2D API](https://developer.mozilla.org/docs/Web/API/Canvas_API),
//! with the HTML canvas implementation serving as the base interface. This allows
//! consumers to write drawing logic generically against `dcanvas::Canvas` while
//! switching backend implementations via cargo features.
//!
//! The default feature set includes the `html` backend, which implements `Canvas`
//! for `web_sys::CanvasRenderingContext2d` on `wasm32`. The optional `vello`
//! backend provides a vector-rendering implementation for native Rust code.

#[cfg(all(feature = "html", target_arch = "wasm32"))]
/// HTML canvas backend implementation for `dcanvas::Canvas`.
pub mod html;

#[cfg(feature = "vello")]
/// Vello backend implementation for `dcanvas::Canvas`.
pub mod vello;

/// Text alignment options for canvas text rendering.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TextAlignment {
    Left,
    Center,
    Right,
}

/// Rounded rectangle corner radii.
///
/// This type is used by the shared canvas interface for drawing rounded rectangles
/// with per-corner radius support.
#[derive(Debug, Clone, Copy)]
pub struct Radii {
    pub top_left_radius: f32,
    pub top_right_radius: f32,
    pub bottom_right_radius: f32,
    pub bottom_left_radius: f32,
}

impl From<f32> for Radii {
    fn from(value: f32) -> Self {
        Radii {
            top_left_radius: value,
            top_right_radius: value,
            bottom_right_radius: value,
            bottom_left_radius: value,
        }
    }
}

impl From<(f32, f32)> for Radii {
    fn from(value: (f32, f32)) -> Self {
        Radii {
            top_left_radius: value.0,
            top_right_radius: value.1,
            bottom_right_radius: value.0,
            bottom_left_radius: value.1,
        }
    }
}

impl From<(f32, f32, f32)> for Radii {
    fn from(value: (f32, f32, f32)) -> Self {
        Radii {
            top_left_radius: value.0,
            top_right_radius: value.1,
            bottom_right_radius: value.2,
            bottom_left_radius: value.1,
        }
    }
}

impl From<(f32, f32, f32, f32)> for Radii {
    fn from(value: (f32, f32, f32, f32)) -> Self {
        let (top_left_radius, top_right_radius, bottom_right_radius, bottom_left_radius) = value;
        Radii {
            top_left_radius,
            top_right_radius,
            bottom_right_radius,
            bottom_left_radius,
        }
    }
}

/// Shared canvas interface for multiple rendering backends.
///
/// The `Canvas` trait exposes a small, HTML-canvas-inspired API based on the
/// [CanvasRenderingContext2D](https://developer.mozilla.org/docs/Web/API/CanvasRenderingContext2D)
/// reference. The HTML backend is the base interface, so
/// `CanvasRenderingContext2d` implements this trait directly when the `html`
/// feature is enabled.
///
/// Use this trait to write backend-agnostic drawing code that can be reused across
/// HTML and native renderers.
pub trait Canvas {
    /// Returns the current width of the drawing surface.
    fn width(&self) -> f32;

    /// Returns the current height of the drawing surface.
    fn height(&self) -> f32;

    /// Sets the current font family and size for text rendering.
    ///
    /// See [CanvasRenderingContext2D.font](https://developer.mozilla.org/docs/Web/API/CanvasRenderingContext2D/font).
    fn font(&mut self, font_family: &str, font_size: f32);

    /// Clears the entire drawing surface.
    ///
    /// See [CanvasRenderingContext2D.clearRect](https://developer.mozilla.org/docs/Web/API/CanvasRenderingContext2D/clearRect).
    fn clear(&mut self);

    /// Begins a new path for drawing shapes.
    ///
    /// See [CanvasRenderingContext2D.beginPath](https://developer.mozilla.org/docs/Web/API/CanvasRenderingContext2D/beginPath).
    fn begin_path(&mut self);

    /// Sets the dash pattern for stroked lines.
    ///
    /// See [CanvasRenderingContext2D.setLineDash](https://developer.mozilla.org/docs/Web/API/CanvasRenderingContext2D/setLineDash).
    fn line_dash(&mut self, segments: &[f32]);

    /// Sets the offset into the dash pattern.
    ///
    /// See [CanvasRenderingContext2D.lineDashOffset](https://developer.mozilla.org/docs/Web/API/CanvasRenderingContext2D/lineDashOffset).
    fn line_dash_offset(&mut self, offset: f32);

    /// Moves the current point to the specified coordinates.
    ///
    /// See [CanvasRenderingContext2D.moveTo](https://developer.mozilla.org/docs/Web/API/CanvasRenderingContext2D/moveTo).
    fn move_to(&mut self, x: f32, y: f32);

    /// Adds a line from the current point to the specified coordinates.
    ///
    /// See [CanvasRenderingContext2D.lineTo](https://developer.mozilla.org/docs/Web/API/CanvasRenderingContext2D/lineTo).
    fn line_to(&mut self, x: f32, y: f32);

    /// Strokes the current path.
    ///
    /// See [CanvasRenderingContext2D.stroke](https://developer.mozilla.org/docs/Web/API/CanvasRenderingContext2D/stroke).
    fn stroke(&mut self);

    /// Fills the current path.
    ///
    /// See [CanvasRenderingContext2D.fill](https://developer.mozilla.org/docs/Web/API/CanvasRenderingContext2D/fill).
    fn fill(&mut self);

    /// Sets the fill color using normalized RGBA components.
    ///
    /// See [CanvasRenderingContext2D.fillStyle](https://developer.mozilla.org/docs/Web/API/CanvasRenderingContext2D/fillStyle).
    fn fill_color(&mut self, r: f32, g: f32, b: f32, a: f32);

    /// Sets the stroke color using normalized RGBA components.
    ///
    /// See [CanvasRenderingContext2D.strokeStyle](https://developer.mozilla.org/docs/Web/API/CanvasRenderingContext2D/strokeStyle).
    fn stroke_color(&mut self, r: f32, g: f32, b: f32, a: f32);

    /// Sets the stroke width.
    ///
    /// See [CanvasRenderingContext2D.lineWidth](https://developer.mozilla.org/docs/Web/API/CanvasRenderingContext2D/lineWidth).
    fn line_width(&mut self, width: f32);

    /// Sets the horizontal text alignment for `fill_text`.
    ///
    /// See [CanvasRenderingContext2D.textAlign](https://developer.mozilla.org/docs/Web/API/CanvasRenderingContext2D/textAlign).
    fn text_align(&mut self, align: TextAlignment);

    /// Draws filled text at the specified position.
    ///
    /// See [CanvasRenderingContext2D.fillText](https://developer.mozilla.org/docs/Web/API/CanvasRenderingContext2D/fillText).
    fn fill_text(&mut self, text: &str, x: f32, y: f32);

    /// Measures the width of a text string in the current font.
    ///
    /// See [CanvasRenderingContext2D.measureText](https://developer.mozilla.org/docs/Web/API/CanvasRenderingContext2D/measureText).
    fn text_width(&mut self, text: &str) -> f32;

    /// Adds a rectangle to the current path.
    ///
    /// See [CanvasRenderingContext2D.rect](https://developer.mozilla.org/docs/Web/API/CanvasRenderingContext2D/rect).
    fn rectangle(&mut self, x: f32, y: f32, width: f32, height: f32);

    /// Adds a rounded rectangle to the current path.
    ///
    /// See [CanvasRenderingContext2D.roundRect](https://developer.mozilla.org/docs/Web/API/CanvasRenderingContext2D/roundRect).
    fn rounded_rectangle(&mut self, x: f32, y: f32, width: f32, height: f32, radii: Radii);

    /// Sets the current transformation matrix.
    ///
    /// See [CanvasRenderingContext2D.setTransform](https://developer.mozilla.org/docs/Web/API/CanvasRenderingContext2D/setTransform).
    fn set_transform(&mut self, a: f32, b: f32, c: f32, d: f32, e: f32, f: f32);

    /// Resets the current transform to identity.
    ///
    /// See [CanvasRenderingContext2D.resetTransform](https://developer.mozilla.org/docs/Web/API/CanvasRenderingContext2D/resetTransform).
    fn reset_transform(&mut self);

    /// Translates the current transformation matrix.
    ///
    /// See [CanvasRenderingContext2D.translate](https://developer.mozilla.org/docs/Web/API/CanvasRenderingContext2D/translate).
    fn translate(&mut self, x: f32, y: f32);
}
