use js_utils::document;
use wasm_bindgen_futures::JsFuture;
use web_sys::{js_sys::Array, wasm_bindgen::JsValue, CanvasRenderingContext2d, FontFace};

use crate::{Canvas, TextAlignment};

impl Canvas for CanvasRenderingContext2d {
    fn width(&self) -> f32 {
        self.canvas().unwrap().width() as f32
    }

    fn height(&self) -> f32 {
        self.canvas().unwrap().height() as f32
    }

    fn clear(&mut self) {
        let canvas = self.canvas().unwrap();
        self.save();
        self.reset_transform();
        self.clear_rect(0.0, 0.0, canvas.width() as f64, canvas.height() as f64);
        self.restore();
    }

    fn begin_path(&mut self) {
        CanvasRenderingContext2d::begin_path(self);
    }

    fn font(&mut self, font_family: &str, font_size: f32) {
        self.set_font(&format!("{}px {}", font_size, font_family));
    }

    fn line_dash(&mut self, segments: &[f32]) {
        let segments_array = Array::new();
        for segment in segments {
            segments_array.push(&JsValue::from_f64(*segment as f64));
        }
        CanvasRenderingContext2d::set_line_dash(self, &segments_array).unwrap();
    }

    fn line_dash_offset(&mut self, offset: f32) {
        CanvasRenderingContext2d::set_line_dash_offset(self, offset as f64);
    }

    fn move_to(&mut self, x: f32, y: f32) {
        CanvasRenderingContext2d::move_to(self, x as f64, y as f64);
    }

    fn line_to(&mut self, x: f32, y: f32) {
        CanvasRenderingContext2d::line_to(self, x as f64, y as f64);
    }

    fn stroke(&mut self) {
        CanvasRenderingContext2d::stroke(self);
    }

    fn fill(&mut self) {
        CanvasRenderingContext2d::fill(self);
    }

    fn fill_color(&mut self, r: f32, g: f32, b: f32, a: f32) {
        let r = (r * 255.0).round() as u32;
        let g = (g * 255.0).round() as u32;
        let b = (b * 255.0).round() as u32;
        CanvasRenderingContext2d::set_fill_style_str(
            self,
            &format!("rgba({}, {}, {}, {})", r, g, b, a),
        );
    }

    fn stroke_color(&mut self, r: f32, g: f32, b: f32, a: f32) {
        let r = (r * 255.0).round() as u32;
        let g = (g * 255.0).round() as u32;
        let b = (b * 255.0).round() as u32;
        CanvasRenderingContext2d::set_stroke_style_str(
            self,
            &format!("rgba({}, {}, {}, {})", r, g, b, a),
        );
    }

    fn line_width(&mut self, width: f32) {
        CanvasRenderingContext2d::set_line_width(self, width as f64);
    }

    fn text_align(&mut self, align: TextAlignment) {
        let align_str = match align {
            TextAlignment::Left => "left",
            TextAlignment::Center => "center",
            TextAlignment::Right => "right",
        };
        CanvasRenderingContext2d::set_text_align(self, align_str);
    }

    fn fill_text(&mut self, text: &str, x: f32, y: f32) {
        CanvasRenderingContext2d::fill_text(self, text, x as f64, y as f64).unwrap();
    }

    fn text_width(&mut self, text: &str) -> f32 {
        CanvasRenderingContext2d::measure_text(&self, text).unwrap().width() as f32
    }

    fn rectangle(&mut self, x: f32, y: f32, width: f32, height: f32) {
        CanvasRenderingContext2d::rect(self, x as f64, y as f64, width as f64, height as f64);
    }

    fn rounded_rectangle(
        &mut self,
        x: f32,
        y: f32,
        width: f32,
        height: f32,
        top_left_radius: f32,
        top_right_radius: f32,
        bottom_right_radius: f32,
        bottom_left_radius: f32,
    ) {
        let radii = Array::new();
        radii.push(&JsValue::from_f64(top_left_radius as f64));
        radii.push(&JsValue::from_f64(top_right_radius as f64));
        radii.push(&JsValue::from_f64(bottom_right_radius as f64));
        radii.push(&JsValue::from_f64(bottom_left_radius as f64));
        CanvasRenderingContext2d::round_rect_with_f64_sequence(
            self,
            x as f64,
            y as f64,
            width as f64,
            height as f64,
            &radii
        ).unwrap();
    }

    fn set_transform(&mut self, a: f32, b: f32, c: f32, d: f32, e: f32, f: f32) {
        CanvasRenderingContext2d::set_transform(
            self, a as f64, b as f64, c as f64, d as f64, e as f64, f as f64,
        )
        .unwrap();
    }

    fn reset_transform(&mut self) {
        CanvasRenderingContext2d::reset_transform(self).unwrap();
    }

    fn translate(&mut self, x: f32, y: f32) {
        CanvasRenderingContext2d::translate(self, x as f64, y as f64).unwrap();
    }
}

pub async fn load_font(font_family: &str, data: &[u8]) -> Result<(), JsValue> {
    let font_face = FontFace::new_with_u8_array(font_family, data)?;
    JsFuture::from(font_face.load()?).await?;
    document().fonts().add(&font_face)?;
    Ok(())
}
