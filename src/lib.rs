#[cfg(all(feature = "html", target_arch = "wasm32"))]
pub mod html;

#[cfg(feature = "vello")]
pub mod vello;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TextAlignment {
    Left,
    Center,
    Right,
}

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

pub trait Canvas {
    fn width(&self) -> f32;
    fn height(&self) -> f32;
    fn font(&mut self, font_family: &str, font_size: f32);
    fn clear(&mut self);
    fn begin_path(&mut self);
    fn line_dash(&mut self, segments: &[f32]);
    fn line_dash_offset(&mut self, offset: f32);
    fn move_to(&mut self, x: f32, y: f32);
    fn line_to(&mut self, x: f32, y: f32);
    fn stroke(&mut self);
    fn fill(&mut self);
    fn fill_color(&mut self, r: f32, g: f32, b: f32, a: f32);
    fn stroke_color(&mut self, r: f32, g: f32, b: f32, a: f32);
    fn line_width(&mut self, width: f32);
    fn text_align(&mut self, align: TextAlignment);
    fn fill_text(&mut self, text: &str, x: f32, y: f32);
    // todo: replace with full measureText feature
    fn text_width(&mut self, text: &str) -> f32;
    fn rectangle(&mut self, x: f32, y: f32, width: f32, height: f32);
    fn rounded_rectangle(&mut self, x: f32, y: f32, width: f32, height: f32, radii: Radii);
    fn set_transform(&mut self, a: f32, b: f32, c: f32, d: f32, e: f32, f: f32);
    fn reset_transform(&mut self);
    fn translate(&mut self, x: f32, y: f32);
}
