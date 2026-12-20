//! HTML canvas backend implementation for [`dcanvas::Canvas`].
//!
//! This module provides the [`Canvas`] trait implementation for
//! [`web_sys::CanvasRenderingContext2d`] when compiling to `wasm32`.
//!
//! [`dcanvas::Canvas`]: crate::Canvas

use js_utils::document;
use wasm_bindgen_futures::JsFuture;
use web_sys::{
    js_sys::Array,
    wasm_bindgen::{JsCast, JsValue},
    CanvasGradient, CanvasPattern, CanvasRenderingContext2d, DomMatrix, FontFace,
};

#[cfg(feature = "text")]
use crate::text::{self, font};
use crate::{
    Brush, Canvas, CompositeOperation, Error, Gradient, LineCap, LineJoin, Pattern, Radii,
};

impl Gradient for CanvasGradient {
    fn add_color_stop(
        &mut self,
        offset: f32,
        red: f32,
        green: f32,
        blue: f32,
        alpha: f32,
    ) -> Result<(), crate::Error> {
        let color_string = html_color_string(red, green, blue, alpha);
        CanvasGradient::add_color_stop(self, offset, &color_string)
            .map_err(|_| Error::InvalidGradientArgument)
    }
}

impl Pattern for CanvasPattern {
    fn set_transform(&mut self, a: f32, b: f32, c: f32, d: f32, e: f32, f: f32) {
        let matrix = DomMatrix::new_with_array32(&mut [a, b, c, d, e, f]).unwrap();
        CanvasPattern::set_transform(&self, matrix.unchecked_ref());
    }
}

impl Canvas for CanvasRenderingContext2d {
    type Gradient = CanvasGradient;
    type Pattern = CanvasPattern;

    fn set_fill_style(&mut self, brush: Brush<Self::Gradient, Self::Pattern>) {
        match brush {
            Brush::Color {
                red,
                green,
                blue,
                alpha,
            } => {
                let color_string = html_color_string(red, green, blue, alpha);
                CanvasRenderingContext2d::set_fill_style_str(self, &color_string);
            }
            Brush::Gradient(gradient) => {
                CanvasRenderingContext2d::set_fill_style_canvas_gradient(&self, &gradient);
            }
            Brush::Pattern(pattern) => {
                CanvasRenderingContext2d::set_fill_style_canvas_pattern(&self, &pattern);
            }
        }
    }

    fn get_fill_style(&self) -> Brush<Self::Gradient, Self::Pattern> {
        let style = CanvasRenderingContext2d::fill_style(self);
        parse_style_value(style)
    }

    #[cfg(feature = "text")]
    fn set_font(&mut self, font: text::Font) {
        CanvasRenderingContext2d::set_font(self, &font.to_string());
    }

    #[cfg(feature = "text")]
    fn get_font(&self) -> Result<text::Font, crate::Error> {
        CanvasRenderingContext2d::font(self).parse()
    }

    fn set_global_alpha(&mut self, alpha: f32) {
        CanvasRenderingContext2d::set_global_alpha(&self, alpha as f64);
    }

    fn get_global_alpha(&self) -> f32 {
        CanvasRenderingContext2d::global_alpha(&self) as f32
    }

    fn set_global_composite_operation(&mut self, operation: CompositeOperation) {
        CanvasRenderingContext2d::set_global_composite_operation(&self, &operation.to_string())
            .expect("failed to set global composite operation");
    }

    fn get_global_composite_operation(&self) -> CompositeOperation {
        CanvasRenderingContext2d::global_composite_operation(&self)
            .expect("failed to get global composite operation")
            .parse()
            .unwrap()
    }

    fn set_line_cap(&mut self, cap: LineCap) {
        CanvasRenderingContext2d::set_line_cap(&self, &cap.to_string());
    }

    fn get_line_cap(&self) -> LineCap {
        CanvasRenderingContext2d::line_cap(&self).parse().unwrap()
    }

    fn set_line_dash(&mut self, segments: &[f32]) {
        let segments_array = Array::new();
        for segment in segments {
            segments_array.push(&JsValue::from_f64(*segment as f64));
        }
        CanvasRenderingContext2d::set_line_dash(self, &segments_array).unwrap();
    }

    fn get_line_dash(&self) -> Vec<f32> {
        CanvasRenderingContext2d::get_line_dash(&self)
            .iter()
            .map(|value| value.as_f64().expect("invalid line dash value") as f32)
            .collect()
    }

    fn set_line_dash_offset(&mut self, offset: f32) {
        CanvasRenderingContext2d::set_line_dash_offset(&self, offset as f64);
    }

    fn get_line_dash_offset(&self) -> f32 {
        CanvasRenderingContext2d::line_dash_offset(&self) as f32
    }

    fn set_line_join(&mut self, join: LineJoin) {
        CanvasRenderingContext2d::set_line_join(&self, &join.to_string());
    }

    fn get_line_join(&self) -> LineJoin {
        CanvasRenderingContext2d::line_join(&self).parse().unwrap()
    }

    fn set_line_width(&mut self, width: f32) {
        CanvasRenderingContext2d::set_line_width(self, width as f64);
    }

    fn get_line_width(&self) -> f32 {
        CanvasRenderingContext2d::line_width(&self) as f32
    }

    fn set_shadow_blur(&mut self, blur: f32) {
        CanvasRenderingContext2d::set_shadow_blur(&self, blur as f64);
    }

    fn get_shadow_blur(&self) -> f32 {
        CanvasRenderingContext2d::shadow_blur(&self) as f32
    }

    fn set_shadow_color(&mut self, red: f32, green: f32, blue: f32, alpha: f32) {
        let color_string = html_color_string(red, green, blue, alpha);
        CanvasRenderingContext2d::set_shadow_color(&self, &color_string);
    }

    fn get_shadow_color(&self) -> (f32, f32, f32, f32) {
        let color_str = CanvasRenderingContext2d::shadow_color(&self);
        parse_style_color(&color_str)
    }

    fn set_shadow_offset(&mut self, x: f32, y: f32) {
        CanvasRenderingContext2d::set_shadow_offset_x(&self, x as f64);
        CanvasRenderingContext2d::set_shadow_offset_y(&self, y as f64);
    }

    fn get_shadow_offset(&self) -> (f32, f32) {
        (
            CanvasRenderingContext2d::shadow_offset_x(&self) as f32,
            CanvasRenderingContext2d::shadow_offset_y(&self) as f32,
        )
    }

    fn set_stroke_style(&mut self, brush: Brush<Self::Gradient, Self::Pattern>) {
        match brush {
            Brush::Color {
                red,
                green,
                blue,
                alpha,
            } => {
                let color_string = html_color_string(red, green, blue, alpha);
                CanvasRenderingContext2d::set_stroke_style_str(self, &color_string);
            }
            Brush::Gradient(gradient) => {
                CanvasRenderingContext2d::set_stroke_style_canvas_gradient(&self, &gradient);
            }
            Brush::Pattern(pattern) => {
                CanvasRenderingContext2d::set_stroke_style_canvas_pattern(&self, &pattern);
            }
        }
    }

    fn get_stroke_style(&self) -> Brush<Self::Gradient, Self::Pattern> {
        let style = CanvasRenderingContext2d::stroke_style(self);
        parse_style_value(style)
    }

    #[cfg(feature = "text")]
    fn set_text_alignment(&mut self, align: text::Alignment) {
        CanvasRenderingContext2d::set_text_align(&self, &align.to_string());
    }

    #[cfg(feature = "text")]
    fn get_text_alignment(&self) -> text::Alignment {
        CanvasRenderingContext2d::text_align(&self).parse().unwrap()
    }

    #[cfg(feature = "text")]
    fn set_text_baseline(&mut self, baseline: text::Baseline) {
        CanvasRenderingContext2d::set_text_baseline(&self, &baseline.to_string());
    }

    #[cfg(feature = "text")]
    fn get_text_baseline(&self) -> text::Baseline {
        CanvasRenderingContext2d::text_baseline(&self)
            .parse()
            .unwrap()
    }

    fn arc(
        &mut self,
        x: f32,
        y: f32,
        radius: f32,
        start_angle: f32,
        end_angle: f32,
        counter_clockwise: bool,
    ) {
        CanvasRenderingContext2d::arc_with_anticlockwise(
            &self,
            x as f64,
            y as f64,
            radius as f64,
            start_angle as f64,
            end_angle as f64,
            counter_clockwise,
        )
        .expect("failed to draw arc");
    }

    fn arc_to(&mut self, x1: f32, y1: f32, x2: f32, y2: f32, radius: f32) {
        CanvasRenderingContext2d::arc_to(
            &self,
            x1 as f64,
            y1 as f64,
            x2 as f64,
            y2 as f64,
            radius as f64,
        )
        .expect("failed to draw arc to");
    }

    fn begin_path(&mut self) {
        CanvasRenderingContext2d::begin_path(self);
    }

    fn bezier_curve_to(&mut self, cp1x: f32, cp1y: f32, cp2x: f32, cp2y: f32, x: f32, y: f32) {
        CanvasRenderingContext2d::bezier_curve_to(
            &self,
            cp1x as f64,
            cp1y as f64,
            cp2x as f64,
            cp2y as f64,
            x as f64,
            y as f64,
        );
    }

    fn clip(&mut self) {
        CanvasRenderingContext2d::clip(&self);
    }

    fn clear(&mut self) {
        let canvas = self.canvas().unwrap();
        self.save();
        self.reset_transform();
        self.clear_rect(0.0, 0.0, canvas.width() as f64, canvas.height() as f64);
        self.restore();
    }

    fn close_path(&mut self) {
        CanvasRenderingContext2d::close_path(&self);
    }

    fn create_linear_gradient(&mut self, x0: f32, y0: f32, x1: f32, y1: f32) -> Self::Gradient {
        CanvasRenderingContext2d::create_linear_gradient(
            &self, x0 as f64, y0 as f64, x1 as f64, y1 as f64,
        )
    }

    fn create_radial_gradient(
        &mut self,
        x0: f32,
        y0: f32,
        r0: f32,
        x1: f32,
        y1: f32,
        r1: f32,
    ) -> Result<Self::Gradient, Error> {
        CanvasRenderingContext2d::create_radial_gradient(
            &self, x0 as f64, y0 as f64, r0 as f64, x1 as f64, y1 as f64, r1 as f64,
        )
        .map_err(|_| Error::InvalidGradientArgument)
    }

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
    ) {
        CanvasRenderingContext2d::ellipse_with_anticlockwise(
            &self,
            x as f64,
            y as f64,
            radius_x as f64,
            radius_y as f64,
            rotation as f64,
            start_angle as f64,
            end_angle as f64,
            counter_clockwise,
        )
        .expect("failed to draw ellipse")
    }

    fn fill(&mut self) {
        CanvasRenderingContext2d::fill(self);
    }

    #[cfg(feature = "text")]
    fn fill_text(&mut self, text: &str, x: f32, y: f32) {
        CanvasRenderingContext2d::fill_text(&self, text, x as f64, y as f64)
            .expect("failed to fill text");
    }

    fn get_transform(&self) -> (f32, f32, f32, f32, f32, f32) {
        let matrix =
            CanvasRenderingContext2d::get_transform(&self).expect("failed to get transform");
        (
            matrix.a() as f32,
            matrix.b() as f32,
            matrix.c() as f32,
            matrix.d() as f32,
            matrix.e() as f32,
            matrix.f() as f32,
        )
    }

    fn line_to(&mut self, x: f32, y: f32) {
        CanvasRenderingContext2d::line_to(self, x as f64, y as f64);
    }

    #[cfg(feature = "text")]
    fn measure_text(&mut self, text: &str) -> text::Metrics {
        let metrics =
            CanvasRenderingContext2d::measure_text(&self, text).expect("failed to measure text");
        text::Metrics {
            width: metrics.width() as f32,
            actual_bounding_box_left: metrics.actual_bounding_box_left() as f32,
            actual_bounding_box_right: metrics.actual_bounding_box_right() as f32,
            font_bounding_box_ascent: metrics.font_bounding_box_ascent() as f32,
            font_bounding_box_descent: metrics.font_bounding_box_descent() as f32,
            actual_bounding_box_ascent: metrics.actual_bounding_box_ascent() as f32,
            actual_bounding_box_descent: metrics.actual_bounding_box_descent() as f32,
        }
    }

    fn move_to(&mut self, x: f32, y: f32) {
        CanvasRenderingContext2d::move_to(self, x as f64, y as f64);
    }

    fn quadratic_curve_to(&mut self, cpx: f32, cpy: f32, x: f32, y: f32) {
        CanvasRenderingContext2d::quadratic_curve_to(
            &self, cpx as f64, cpy as f64, x as f64, y as f64,
        );
    }

    fn rectangle(&mut self, x: f32, y: f32, width: f32, height: f32) {
        CanvasRenderingContext2d::rect(self, x as f64, y as f64, width as f64, height as f64);
    }

    fn reset_transform(&mut self) {
        CanvasRenderingContext2d::reset_transform(&self).expect("failed to reset transform");
    }

    fn restore(&mut self) {
        CanvasRenderingContext2d::restore(&self);
    }

    fn rotate(&mut self, angle: f32) {
        CanvasRenderingContext2d::rotate(&self, angle as f64).expect("failed to rotate");
    }

    fn rounded_rectangle(&mut self, x: f32, y: f32, width: f32, height: f32, radii: Radii) {
        let radii_array = Array::new();
        radii_array.push(&JsValue::from_f64(radii.top_left_radius as f64));
        radii_array.push(&JsValue::from_f64(radii.top_right_radius as f64));
        radii_array.push(&JsValue::from_f64(radii.bottom_right_radius as f64));
        radii_array.push(&JsValue::from_f64(radii.bottom_left_radius as f64));
        CanvasRenderingContext2d::round_rect_with_f64_sequence(
            self,
            x as f64,
            y as f64,
            width as f64,
            height as f64,
            &radii_array,
        )
        .unwrap();
    }

    fn save(&mut self) {
        CanvasRenderingContext2d::save(&self);
    }

    fn scale(&mut self, x: f32, y: f32) {
        CanvasRenderingContext2d::scale(&self, x as f64, y as f64).expect("failed to scale");
    }

    fn stroke(&mut self) {
        CanvasRenderingContext2d::stroke(self);
    }

    #[cfg(feature = "text")]
    fn stroke_text(&mut self, text: &str, x: f32, y: f32) {
        CanvasRenderingContext2d::stroke_text(&self, text, x as f64, y as f64)
            .expect("failed to stroke text");
    }

    fn set_transform(&mut self, a: f32, b: f32, c: f32, d: f32, e: f32, f: f32) {
        CanvasRenderingContext2d::set_transform(
            &self, a as f64, b as f64, c as f64, d as f64, e as f64, f as f64,
        )
        .expect("failed to set transform");
    }

    fn transform(&mut self, a: f32, b: f32, c: f32, d: f32, e: f32, f: f32) {
        CanvasRenderingContext2d::transform(
            &self, a as f64, b as f64, c as f64, d as f64, e as f64, f as f64,
        )
        .expect("failed to transform");
    }

    fn translate(&mut self, x: f32, y: f32) {
        CanvasRenderingContext2d::translate(self, x as f64, y as f64).unwrap();
    }

    fn width(&self) -> f32 {
        self.canvas().unwrap().width() as f32
    }

    fn height(&self) -> f32 {
        self.canvas().unwrap().height() as f32
    }
}

/// Loads a font into the browser environment for HTML canvas text rendering.
///
/// This helper registers the given font family using the browser
/// [FontFace API](https://developer.mozilla.org/docs/Web/API/FontFace),
/// allowing subsequent calls to [`Canvas::font`] and [`Canvas::fill_text`] to use the
/// loaded font.
#[cfg(feature = "text")]
pub async fn load_font(
    data: &[u8],
    font_family: &str,
    style: Option<font::Style>,
    weight: Option<font::Weight>,
) -> Result<(), JsValue> {
    let font_face = FontFace::new_with_u8_array(font_family, data)?;
    JsFuture::from(font_face.load()?).await?;
    if let Some(style) = style {
        font_face.set_style(&style.to_string());
    }
    if let Some(weight) = weight {
        font_face.set_weight(&weight.to_string());
    }
    document().fonts().add(&font_face)?;
    Ok(())
}

fn html_color_string(r: f32, g: f32, b: f32, a: f32) -> String {
    let r = (r * 255.0).round() as u32;
    let g = (g * 255.0).round() as u32;
    let b = (b * 255.0).round() as u32;
    format!("rgba({}, {}, {}, {})", r, g, b, a)
}

fn parse_style_value(style: JsValue) -> Brush<CanvasGradient, CanvasPattern> {
    if let Some(color_str) = style.as_string() {
        parse_style_color(&color_str).into()
    } else if let Some(gradient) = style.dyn_ref::<CanvasGradient>() {
        Brush::Gradient(gradient.clone())
    } else if let Some(pattern) = style.dyn_ref::<CanvasPattern>() {
        Brush::Pattern(pattern.clone())
    } else {
        Brush::Color {
            red: 0.0,
            green: 0.0,
            blue: 0.0,
            alpha: 1.0,
        }
    }
}

fn parse_style_color(color_str: &str) -> (f32, f32, f32, f32) {
    csscolorparser::parse(&color_str)
        .map(|color| {
            (
                color.r as f32,
                color.g as f32,
                color.b as f32,
                color.a as f32,
            )
        })
        .unwrap_or((0.0, 0.0, 0.0, 1.0))
}
