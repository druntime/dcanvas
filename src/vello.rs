use std::{
    collections::HashMap,
    sync::{Arc, LazyLock, RwLock},
};

use skrifa::{raw::FileRef, FontRef, MetadataProvider};
use vello::{
    kurbo::{Affine, Cap, PathEl, Point, Rect, RoundedRect, Shape, Stroke, Vec2},
    peniko::{color::palette, Blob, Color, Fill, Font},
    Glyph, Scene,
};

use crate::TextAlignment;

static FONTS: LazyLock<RwLock<HashMap<String, Font>>> =
    LazyLock::new(|| RwLock::new(HashMap::new()));

pub struct Canvas {
    width: f32,
    height: f32,
    pub stroke: Stroke,
    pub stroke_color: Color,
    pub fill_color: Color,
    pub transform: Affine,
    pub font_family: String,
    pub font_size: f32,
    pub text_align: TextAlignment,
    path_elements: Vec<PathEl>,
}

impl Canvas {
    pub fn new(width: f32, height: f32) -> Canvas {
        Canvas {
            width,
            height,
            stroke: Stroke::new(1.0).with_caps(Cap::Butt),
            stroke_color: palette::css::BLACK,
            fill_color: palette::css::BLACK,
            transform: Affine::IDENTITY,
            font_family: "sans-serif".to_string(),
            font_size: 10.0,
            text_align: TextAlignment::Left,
            path_elements: vec![],
        }
    }

    pub fn set_size(&mut self, width: f32, height: f32) {
        self.width = width;
        self.height = height;
    }

    pub fn with_scene<'a>(&'a mut self, scene: &'a mut Scene) -> CanvasWithScene<'a> {
        CanvasWithScene {
            canvas: self,
            scene,
        }
    }
}

pub struct CanvasWithScene<'a> {
    canvas: &'a mut Canvas,
    scene: &'a mut Scene,
}

impl CanvasWithScene<'_> {
    pub fn canvas(&mut self) -> &mut Canvas {
        self.canvas
    }

    pub fn scene(&mut self) -> &mut Scene {
        self.scene
    }
}

impl crate::Canvas for CanvasWithScene<'_> {
    fn width(&self) -> f32 {
        self.canvas.width
    }

    fn height(&self) -> f32 {
        self.canvas.height
    }

    fn font(&mut self, font_family: &str, font_size: f32) {
        self.canvas.font_family.clear();
        self.canvas.font_family.push_str(font_family);
        self.canvas.font_size = font_size;
    }

    fn clear(&mut self) {
        self.scene.reset();
    }

    fn begin_path(&mut self) {
        self.canvas.path_elements.clear();
    }

    fn line_dash(&mut self, segments: &[f32]) {
        self.canvas.stroke.dash_pattern.clear();
        self.canvas
            .stroke
            .dash_pattern
            .extend(segments.iter().map(|f| *f as f64));
    }

    fn line_dash_offset(&mut self, offset: f32) {
        self.canvas.stroke.dash_offset = offset as f64;
    }

    fn move_to(&mut self, x: f32, y: f32) {
        self.canvas
            .path_elements
            .push(PathEl::MoveTo(Point::new(x as f64, y as f64)));
    }

    fn line_to(&mut self, x: f32, y: f32) {
        self.canvas
            .path_elements
            .push(PathEl::LineTo(Point::new(x as f64, y as f64)));
    }

    fn stroke(&mut self) {
        self.scene.stroke(
            &self.canvas.stroke,
            self.canvas.transform,
            self.canvas.stroke_color,
            None,
            &self.canvas.path_elements.as_slice(),
        );
    }

    fn fill(&mut self) {
        self.scene.fill(
            Fill::NonZero,
            self.canvas.transform,
            self.canvas.fill_color,
            None,
            &self.canvas.path_elements.as_slice(),
        );
    }

    fn fill_color(&mut self, r: f32, g: f32, b: f32, a: f32) {
        self.canvas.fill_color = Color::new([r, g, b, a])
    }

    fn stroke_color(&mut self, r: f32, g: f32, b: f32, a: f32) {
        self.canvas.stroke_color = Color::new([r, g, b, a])
    }

    fn line_width(&mut self, width: f32) {
        self.canvas.stroke.width = width as f64;
    }

    fn text_align(&mut self, align: crate::TextAlignment) {
        self.canvas.text_align = align;
    }

    fn fill_text(&mut self, text: &str, x: f32, y: f32) {
        let fonts = FONTS.read().unwrap();
        let font = fonts
            .get(&self.canvas.font_family)
            .unwrap_or_else(|| panic!("font '{}' is not available", self.canvas.font_family));

        let font_ref = to_font_ref(font).unwrap();
        let axes = font_ref.axes();
        let var_loc = axes.location::<&[(&str, f32)]>(&[]);
        let charmap = font_ref.charmap();
        let font_size = skrifa::instance::Size::new(self.canvas.font_size);
        let glyph_metrics = font_ref.glyph_metrics(font_size, &var_loc);
        let mut x = match self.canvas.text_align {
            TextAlignment::Left => x,
            TextAlignment::Center | TextAlignment::Right => {
                let total_width: f32 = text
                    .chars()
                    .map(|ch| {
                        glyph_metrics
                            .advance_width(charmap.map(ch).unwrap_or_default())
                            .unwrap_or_default()
                    })
                    .sum();
                if matches!(self.canvas.text_align, TextAlignment::Center) {
                    x - total_width * 0.5
                } else {
                    x - total_width
                }
            }
        };
        self.scene
            .draw_glyphs(font)
            .font_size(self.canvas.font_size)
            .brush(self.canvas.fill_color)
            .transform(self.canvas.transform)
            .normalized_coords(bytemuck::cast_slice(var_loc.coords()))
            .hint(false)
            .draw(
                Fill::NonZero,
                text.chars().filter_map(|ch| {
                    let gid = charmap.map(ch).unwrap_or_default();
                    let advance = glyph_metrics.advance_width(gid).unwrap_or_default();
                    let glyph = Some(Glyph {
                        id: gid.to_u32(),
                        x,
                        y,
                    });
                    x += advance;
                    glyph
                }),
            );
    }

    fn text_width(&mut self, text: &str) -> f32 {
        let fonts = FONTS.read().unwrap();
        let font = fonts
            .get(&self.canvas.font_family)
            .unwrap_or_else(|| panic!("font '{}' is not available", self.canvas.font_family));

        let font_ref = to_font_ref(font).unwrap();
        let axes = font_ref.axes();
        let var_loc = axes.location::<&[(&str, f32)]>(&[]);
        let charmap = font_ref.charmap();
        let font_size = skrifa::instance::Size::new(self.canvas.font_size);
        let glyph_metrics = font_ref.glyph_metrics(font_size, &var_loc);
        text.chars()
            .map(|ch| {
                glyph_metrics
                    .advance_width(charmap.map(ch).unwrap_or_default())
                    .unwrap_or_default()
            })
            .sum()
    }

    fn rectangle(&mut self, x: f32, y: f32, width: f32, height: f32) {
        let rectangle = Rect::new(x as f64, y as f64, (x + width) as f64, (y + height) as f64);
        self.canvas
            .path_elements
            .extend(rectangle.path_elements(0.1));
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
        let rounded_rectangle = RoundedRect::new(
            x as f64,
            y as f64,
            (x + width) as f64,
            (y + height) as f64,
            (
                top_left_radius as f64,
                top_right_radius as f64,
                bottom_right_radius as f64,
                bottom_left_radius as f64,
            ),
        );
        self.canvas
            .path_elements
            .extend(rounded_rectangle.path_elements(0.1));
    }

    fn set_transform(&mut self, a: f32, b: f32, c: f32, d: f32, e: f32, f: f32) {
        self.canvas.transform =
            Affine::new([a as f64, b as f64, c as f64, d as f64, e as f64, f as f64]);
    }

    fn reset_transform(&mut self) {
        self.canvas.transform = Affine::IDENTITY;
    }

    fn translate(&mut self, x: f32, y: f32) {
        self.canvas.transform = self
            .canvas
            .transform
            .pre_translate(Vec2::new(x as f64, y as f64));
    }
}

pub fn load_font(font_family: &str, data: &[u8]) {
    let font_data = Arc::new(data.to_vec());
    let font = Font::new(Blob::new(font_data), 0);
    FONTS.write().unwrap().insert(font_family.to_string(), font);
}

fn to_font_ref(font: &Font) -> Option<FontRef<'_>> {
    let file_ref = FileRef::new(font.data.as_ref()).ok()?;
    match file_ref {
        FileRef::Font(font) => Some(font),
        FileRef::Collection(collection) => collection.get(font.index).ok(),
    }
}
