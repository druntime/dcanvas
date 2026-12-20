#[cfg(feature = "text")]
use crate::text;
use crate::{Brush, CompositeOperation, Error, LineCap, LineJoin, Radii};

/// A gradient fill style used for coloring shapes and text.
pub trait Gradient {
    /// Adds a color stop to the gradient at the specified offset.
    ///  
    /// See [CanvasGradient.addColorStop](https://developer.mozilla.org/en-US/docs/Web/API/CanvasGradient/addColorStop).
    fn add_color_stop(
        &mut self,
        offset: f32,
        red: f32,
        green: f32,
        blue: f32,
        alpha: f32,
    ) -> Result<(), Error>;
}

/// A repeating image pattern used for filling shapes.
pub trait Pattern {
    /// Sets the transformation matrix for the pattern.
    ///
    /// See [CanvasPattern.setTransform](https://developer.mozilla.org/en-US/docs/Web/API/CanvasPattern/setTransform).
    fn set_transform(&mut self, a: f32, b: f32, c: f32, d: f32, e: f32, f: f32);
}

/// Shared canvas interface for multiple rendering backends.
///
/// The `Canvas` trait exposes a small, HTML-canvas-inspired API based on the
/// [CanvasRenderingContext2D](https://developer.mozilla.org/docs/Web/API/CanvasRenderingContext2D)
/// reference.
///
/// Use this trait to write backend-agnostic drawing code that can be reused across
/// HTML and native renderers.
pub trait Canvas {
    /// The associated gradient type of the canvas backend.
    type Gradient: Gradient;

    /// The associated pattern type of the canvas backend.
    type Pattern: Pattern;

    /// Sets the current fill style for drawing operations.
    ///
    /// See [CanvasRenderingContext2D.fillStyle](https://developer.mozilla.org/docs/Web/API/CanvasRenderingContext2D/fillStyle).
    fn set_fill_style(&mut self, brush: Brush<Self::Gradient, Self::Pattern>);

    /// Returns the current fill style for drawing operations.
    ///
    /// See [CanvasRenderingContext2D.fillStyle](https://developer.mozilla.org/docs/Web/API/CanvasRenderingContext2D/fillStyle).
    fn get_fill_style(&self) -> Brush<Self::Gradient, Self::Pattern>;

    /// Sets the current font for text rendering.
    ///
    /// See [CanvasRenderingContext2D.font](https://developer.mozilla.org/docs/Web/API/CanvasRenderingContext2D/font).
    #[cfg(feature = "text")]
    fn set_font(&mut self, font: text::Font);

    /// Returns the current font for text rendering.
    ///
    /// See [CanvasRenderingContext2D.font](https://developer.mozilla.org/docs/Web/API/CanvasRenderingContext2D/font).
    #[cfg(feature = "text")]
    fn get_font(&self) -> Result<text::Font, Error>;

    /// Sets the global alpha value for all drawing operations.
    ///
    /// See [CanvasRenderingContext2D.globalAlpha](https://developer.mozilla.org/docs/Web/API/CanvasRenderingContext2D/globalAlpha).
    fn set_global_alpha(&mut self, alpha: f32);

    /// Returns the current global alpha value for all drawing operations.
    ///
    /// See [CanvasRenderingContext2D.globalAlpha](https://developer.mozilla.org/docs/Web/API/CanvasRenderingContext2D/globalAlpha).
    fn get_global_alpha(&self) -> f32;

    /// Sets the global composite operation for all drawing operations.
    ///
    /// See [CanvasRenderingContext2D.globalCompositeOperation](https://developer.mozilla.org/docs/Web/API/CanvasRenderingContext2D/globalCompositeOperation).
    fn set_global_composite_operation(&mut self, operation: CompositeOperation);

    /// Returns the current global composite operation for all drawing operations.
    ///
    /// See [CanvasRenderingContext2D.globalCompositeOperation](https://developer.mozilla.org/docs/Web/API/CanvasRenderingContext2D/globalCompositeOperation).
    fn get_global_composite_operation(&self) -> CompositeOperation;

    /// Sets the line cap style for stroked lines.
    ///
    /// See [CanvasRenderingContext2D.lineCap](https://developer.mozilla.org/docs/Web/API/CanvasRenderingContext2D/lineCap).
    fn set_line_cap(&mut self, cap: LineCap);

    /// Returns the current line cap style for stroked lines.
    ///
    /// See [CanvasRenderingContext2D.lineCap](https://developer.mozilla.org/docs/Web/API/CanvasRenderingContext2D/lineCap).
    fn get_line_cap(&self) -> LineCap;

    /// Sets the dash pattern for stroked lines.
    ///
    /// See [CanvasRenderingContext2D.setLineDash](https://developer.mozilla.org/docs/Web/API/CanvasRenderingContext2D/setLineDash).
    fn set_line_dash(&mut self, segments: &[f32]);

    /// Returns the current dash pattern for stroked lines.
    ///
    /// See [CanvasRenderingContext2D.getLineDash](https://developer.mozilla.org/docs/Web/API/CanvasRenderingContext2D/getLineDash).
    fn get_line_dash(&self) -> Vec<f32>;

    /// Sets the offset into the dash pattern.
    ///
    /// See [CanvasRenderingContext2D.lineDashOffset](https://developer.mozilla.org/docs/Web/API/CanvasRenderingContext2D/lineDashOffset).
    fn set_line_dash_offset(&mut self, offset: f32);

    /// Returns the current offset into the dash pattern.
    ///
    /// See [CanvasRenderingContext2D.lineDashOffset](https://developer.mozilla.org/docs/Web/API/CanvasRenderingContext2D/lineDashOffset).
    fn get_line_dash_offset(&self) -> f32;

    /// Sets the line join style for stroked lines.
    ///
    /// See [CanvasRenderingContext2D.lineJoin](https://developer.mozilla.org/docs/Web/API/CanvasRenderingContext2D/lineJoin).
    fn set_line_join(&mut self, join: LineJoin);

    /// Returns the current line join style for stroked lines.
    ///
    /// See [CanvasRenderingContext2D.lineJoin](https://developer.mozilla.org/docs/Web/API/CanvasRenderingContext2D/lineJoin).
    fn get_line_join(&self) -> LineJoin;

    /// Sets the stroke width.
    ///
    /// See [CanvasRenderingContext2D.lineWidth](https://developer.mozilla.org/docs/Web/API/CanvasRenderingContext2D/lineWidth).
    fn set_line_width(&mut self, width: f32);

    /// Returns the current stroke width.
    ///
    /// See [CanvasRenderingContext2D.lineWidth](https://developer.mozilla.org/docs/Web/API/CanvasRenderingContext2D/lineWidth).
    fn get_line_width(&self) -> f32;

    /// Sets the current shadow blur.
    ///
    /// See [CanvasRenderingContext2D.shadowBlur](https://developer.mozilla.org/docs/Web/API/CanvasRenderingContext2D/shadowBlur).
    fn set_shadow_blur(&mut self, blur: f32);

    /// Gets the current shadow color.
    ///
    /// See [CanvasRenderingContext2D.shadowBlur](https://developer.mozilla.org/docs/Web/API/CanvasRenderingContext2D/shadowBlur).
    fn get_shadow_blur(&self) -> f32;

    /// Sets the current shadow color.
    ///
    /// See [CanvasRenderingContext2D.shadowColor](https://developer.mozilla.org/docs/Web/API/CanvasRenderingContext2D/shadowColor).
    fn set_shadow_color(&mut self, red: f32, green: f32, blue: f32, alpha: f32);

    /// Gets the current shadow color.
    ///
    /// See [CanvasRenderingContext2D.shadowColor](https://developer.mozilla.org/docs/Web/API/CanvasRenderingContext2D/shadowColor).
    fn get_shadow_color(&self) -> (f32, f32, f32, f32);

    /// Sets the current shadow offset.
    ///
    /// See [CanvasRenderingContext2D.shadowOffsetX](https://developer.mozilla.org/docs/Web/API/CanvasRenderingContext2D/shadowOffsetX) and
    /// [CanvasRenderingContext2D.shadowOffsetY](https://developer.mozilla.org/docs/Web/API/CanvasRenderingContext2D/shadowOffsetY).
    fn set_shadow_offset(&mut self, x: f32, y: f32);

    /// Gets the current shadow offset.
    ///
    /// See [CanvasRenderingContext2D.shadowOffsetX](https://developer.mozilla.org/docs/Web/API/CanvasRenderingContext2D/shadowOffsetX) and
    /// [CanvasRenderingContext2D.shadowOffsetY](https://developer.mozilla.org/docs/Web/API/CanvasRenderingContext2D/shadowOffsetY).
    fn get_shadow_offset(&self) -> (f32, f32);

    /// Sets the current stroke style for drawing operations.
    ///
    /// See [CanvasRenderingContext2D.strokeStyle](https://developer.mozilla.org/docs/Web/API/CanvasRenderingContext2D/strokeStyle).
    fn set_stroke_style(&mut self, brush: Brush<Self::Gradient, Self::Pattern>);

    /// Returns the current stroke style for drawing operations.
    ///
    /// See [CanvasRenderingContext2D.strokeStyle](https://developer.mozilla.org/docs/Web/API/CanvasRenderingContext2D/strokeStyle).
    fn get_stroke_style(&self) -> Brush<Self::Gradient, Self::Pattern>;

    /// Sets the horizontal text alignment for drawing text.
    ///
    /// See [CanvasRenderingContext2D.textAlign](https://developer.mozilla.org/docs/Web/API/CanvasRenderingContext2D/textAlign).
    #[cfg(feature = "text")]
    fn set_text_alignment(&mut self, align: text::Alignment);

    /// Returns the current horizontal text alignment for drawing text.
    ///
    /// See [CanvasRenderingContext2D.textAlign](https://developer.mozilla.org/docs/Web/API/CanvasRenderingContext2D/textAlign).
    #[cfg(feature = "text")]
    fn get_text_alignment(&self) -> text::Alignment;

    /// Sets the current text baseline for drawing text.
    ///
    /// See [CanvasRenderingContext2D.textAlign](https://developer.mozilla.org/docs/Web/API/CanvasRenderingContext2D/textBaseline).
    #[cfg(feature = "text")]
    fn set_text_baseline(&mut self, baseline: text::Baseline);

    /// Returns the current text baseline for drawing text.
    ///
    /// See [CanvasRenderingContext2D.textAlign](https://developer.mozilla.org/docs/Web/API/CanvasRenderingContext2D/textBaseline).
    #[cfg(feature = "text")]
    fn get_text_baseline(&self) -> text::Baseline;

    /// Adds a circular arc to the current path.
    ///
    /// See [CanvasRenderingContext2D.arc](https://developer.mozilla.org/docs/Web/API/CanvasRenderingContext2D/arc).
    fn arc(
        &mut self,
        x: f32,
        y: f32,
        radius: f32,
        start_angle: f32,
        end_angle: f32,
        counter_clockwise: bool,
    );

    /// Adds a circular arc to the current path.
    ///
    /// See [CanvasRenderingContext2D.arcTo](https://developer.mozilla.org/docs/Web/API/CanvasRenderingContext2D/arcTo).
    fn arc_to(&mut self, x1: f32, y1: f32, x2: f32, y2: f32, radius: f32);

    /// Begins a new path for drawing shapes.
    ///
    /// See [CanvasRenderingContext2D.beginPath](https://developer.mozilla.org/docs/Web/API/CanvasRenderingContext2D/beginPath).
    fn begin_path(&mut self);

    /// Adds a bezier curve to the current path.
    ///
    /// See [CanvasRenderingContext2D.bezierCurveTo](https://developer.mozilla.org/docs/Web/API/CanvasRenderingContext2D/bezierCurveTo).
    fn bezier_curve_to(&mut self, cp1x: f32, cp1y: f32, cp2x: f32, cp2y: f32, x: f32, y: f32);

    /// Turn current path into clipping region.
    ///
    /// See [CanvasRenderingContext2D.clip](https://developer.mozilla.org/docs/Web/API/CanvasRenderingContext2D/clip).
    fn clip(&mut self);

    /// Clears the entire drawing surface.
    ///
    /// See [CanvasRenderingContext2D.clearRect](https://developer.mozilla.org/docs/Web/API/CanvasRenderingContext2D/clearRect).
    fn clear(&mut self);

    /// Closes the current path.
    ///
    /// See [CanvasRenderingContext2D.clearRect](https://developer.mozilla.org/docs/Web/API/CanvasRenderingContext2D/closePath).
    fn close_path(&mut self);

    /// Creates a linear gradient between two points.
    ///
    /// See [CanvasRenderingContext2D.createLinearGradient](https://developer.mozilla.org/docs/Web/API/CanvasRenderingContext2D/createLinearGradient).
    fn create_linear_gradient(&mut self, x0: f32, y0: f32, x1: f32, y1: f32) -> Self::Gradient;

    /// Creates a radial gradient between two circles.
    ///
    /// See [CanvasRenderingContext2D.createRadialGradient](https://developer.mozilla.org/docs/Web/API/CanvasRenderingContext2D/createRadialGradient).
    fn create_radial_gradient(
        &mut self,
        x0: f32,
        y0: f32,
        r0: f32,
        x1: f32,
        y1: f32,
        r1: f32,
    ) -> Result<Self::Gradient, Error>;

    /// Adds an elliptical arc to the current path.
    ///
    /// See [CanvasRenderingContext2D.ellipse](https://developer.mozilla.org/docs/Web/API/CanvasRenderingContext2D/ellipse).
    #[allow(clippy::too_many_arguments)]
    fn ellipse(
        &mut self,
        x: f32,
        y: f32,
        radius_x: f32,
        radius_y: f32,
        rotation: f32,
        start_angle: f32,
        end_angle: f32,
        counter_clockwise: bool,
    );

    /// Fills the current path.
    ///
    /// See [CanvasRenderingContext2D.fill](https://developer.mozilla.org/docs/Web/API/CanvasRenderingContext2D/fill).
    fn fill(&mut self);

    /// Draws filled text at the specified position.
    ///
    /// See [CanvasRenderingContext2D.fillText](https://developer.mozilla.org/docs/Web/API/CanvasRenderingContext2D/fillText).
    #[cfg(feature = "text")]
    fn fill_text(&mut self, text: &str, x: f32, y: f32);

    /// Returns the current transformation matrix.
    ///
    /// See [CanvasRenderingContext2D.getTransform](https://developer.mozilla.org/docs/Web/API/CanvasRenderingContext2D/getTransform).
    fn get_transform(&self) -> (f32, f32, f32, f32, f32, f32);

    /// Adds a line from the current point to the specified coordinates.
    ///
    /// See [CanvasRenderingContext2D.lineTo](https://developer.mozilla.org/docs/Web/API/CanvasRenderingContext2D/lineTo).
    fn line_to(&mut self, x: f32, y: f32);

    /// Measures the dimensions of text without rendering it.
    ///
    /// See [CanvasRenderingContext2D.measureText](https://developer.mozilla.org/docs/Web/API/CanvasRenderingContext2D/measureText).
    #[cfg(feature = "text")]
    fn measure_text(&mut self, text: &str) -> text::Metrics;

    /// Moves the current point to the specified coordinates.
    ///
    /// See [CanvasRenderingContext2D.moveTo](https://developer.mozilla.org/docs/Web/API/CanvasRenderingContext2D/moveTo).
    fn move_to(&mut self, x: f32, y: f32);

    /// Adds a quadratic bezier curve to the current path.
    ///
    /// See [CanvasRenderingContext2D.quadraticCurveTo](https://developer.mozilla.org/docs/Web/API/CanvasRenderingContext2D/quadraticCurveTo).
    fn quadratic_curve_to(&mut self, cpx: f32, cpy: f32, x: f32, y: f32);

    /// Adds a rectangle to the current path.
    ///
    /// See [CanvasRenderingContext2D.rect](https://developer.mozilla.org/docs/Web/API/CanvasRenderingContext2D/rect).
    fn rectangle(&mut self, x: f32, y: f32, width: f32, height: f32);

    /// Resets the current transform to identity.
    ///
    /// See [CanvasRenderingContext2D.resetTransform](https://developer.mozilla.org/docs/Web/API/CanvasRenderingContext2D/resetTransform).
    fn reset_transform(&mut self);

    /// Restores the graphics state that was previously saved with `save()`.
    ///
    /// See [CanvasRenderingContext2D.restore](https://developer.mozilla.org/docs/Web/API/CanvasRenderingContext2D/restore).
    fn restore(&mut self);

    /// Rotates the current transformation matrix by the specified angle in radians.
    ///
    /// See [CanvasRenderingContext2D.rotate](https://developer.mozilla.org/docs/Web/API/CanvasRenderingContext2D/rotate).
    fn rotate(&mut self, angle: f32);

    /// Adds a rounded rectangle to the current path.
    ///
    /// See [CanvasRenderingContext2D.roundRect](https://developer.mozilla.org/docs/Web/API/CanvasRenderingContext2D/roundRect).
    fn rounded_rectangle(&mut self, x: f32, y: f32, width: f32, height: f32, radii: Radii);

    /// Saves the current graphics state (fill style, stroke style, transformation, etc.).
    ///
    /// See [CanvasRenderingContext2D.save](https://developer.mozilla.org/docs/Web/API/CanvasRenderingContext2D/save).
    fn save(&mut self);

    /// Scales the current transformation matrix.
    ///
    /// See [CanvasRenderingContext2D.scale](https://developer.mozilla.org/docs/Web/API/CanvasRenderingContext2D/scale).
    fn scale(&mut self, x: f32, y: f32);

    /// Strokes the current path.
    ///
    /// See [CanvasRenderingContext2D.stroke](https://developer.mozilla.org/docs/Web/API/CanvasRenderingContext2D/stroke).
    fn stroke(&mut self);

    /// Draws the outline of text at the specified position.
    ///
    /// See [CanvasRenderingContext2D.strokeText](https://developer.mozilla.org/docs/Web/API/CanvasRenderingContext2D/strokeText).
    #[cfg(feature = "text")]
    fn stroke_text(&mut self, text: &str, x: f32, y: f32);

    /// Sets the current transformation matrix.
    ///
    /// See [CanvasRenderingContext2D.setTransform](https://developer.mozilla.org/docs/Web/API/CanvasRenderingContext2D/setTransform).
    fn set_transform(&mut self, a: f32, b: f32, c: f32, d: f32, e: f32, f: f32);

    /// Multiplies the current transformation matrix by the specified matrix.
    ///
    /// See [CanvasRenderingContext2D.transform](https://developer.mozilla.org/docs/Web/API/CanvasRenderingContext2D/transform).
    fn transform(&mut self, a: f32, b: f32, c: f32, d: f32, e: f32, f: f32);

    /// Translates the current transformation matrix.
    ///
    /// See [CanvasRenderingContext2D.translate](https://developer.mozilla.org/docs/Web/API/CanvasRenderingContext2D/translate).
    fn translate(&mut self, x: f32, y: f32);

    /// Returns the current width of the drawing surface.
    fn width(&self) -> f32;

    /// Returns the current height of the drawing surface.
    fn height(&self) -> f32;
}
