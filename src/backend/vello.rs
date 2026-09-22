#![warn(missing_docs)]
#![cfg_attr(docsrs, feature(doc_cfg))]

//! Vello backend implementation for the [`dcanvas::Canvas`] trait.
//!
//! This module provides a native rendering backend powered by [Vello] and [skrifa].
//! It exposes a [`Canvas`] wrapper that can be paired with a [`vello::Scene`] via
//! [`CanvasWithScene`] and used through the shared [`dcanvas::Canvas`] trait.
//!
//! [Vello]: vello
//! [`dcanvas::Canvas`]: crate::Canvas

use vello::{
    kurbo::{Affine, Cap, Join, PathEl, Point, Rect, RoundedRect, Shape as _, Stroke, Vec2},
    peniko::{
        color::{AlphaColor, Srgb},
        BlendMode, Brush, ColorStop, Compose, Fill, Gradient, GradientKind, LinearGradientPosition,
        Mix, RadialGradientPosition,
    },
    Scene,
};

use crate::Radii;

//static FONTS: LazyLock<RwLock<HashMap<String, FontData>>> =
//    LazyLock::new(|| RwLock::new(HashMap::new()));

#[derive(Debug, Clone)]
struct State {
    global_alpha: f32,
    global_composite_operation: crate::CompositeOperation,
    stroke: Stroke,
    stroke_style: crate::Brush<Gradient, Pattern>,
    fill_style: crate::Brush<Gradient, Pattern>,
    transform: Affine,
}

impl State {
    fn new() -> Self {
        State {
            global_alpha: 1.0,
            global_composite_operation: crate::CompositeOperation::default(),
            stroke: Stroke::new(1.0).with_caps(Cap::Butt),
            stroke_style: crate::Brush::Color {
                red: 0.0,
                green: 0.0,
                blue: 0.0,
                alpha: 1.0,
            },
            fill_style: crate::Brush::Color {
                red: 0.0,
                green: 0.0,
                blue: 0.0,
                alpha: 1.0,
            },
            transform: Affine::IDENTITY,
        }
    }
}

impl crate::Gradient for Gradient {
    fn add_color_stop(
        &mut self,
        offset: f32,
        red: f32,
        green: f32,
        blue: f32,
        alpha: f32,
    ) -> Result<(), crate::Error> {
        if !(0.0..=1.0).contains(&offset) {
            return Err(crate::Error::InvalidGradientArgument);
        }

        let color = AlphaColor::<Srgb>::new((red, green, blue, alpha).into()).into();
        self.stops.push(ColorStop { offset, color });

        Ok(())
    }
}

#[derive(Debug, Clone)]
pub struct Pattern {}

impl crate::Pattern for Pattern {
    fn set_transform(&mut self, a: f32, b: f32, c: f32, d: f32, e: f32, f: f32) {
        todo!()
    }
}

/// [Vello] backend canvas state.
///
/// This struct stores the current rendering state and path data for a [vello]-based
/// implementation of [`dcanvas::Canvas`].
///
/// [Vello]: vello
/// [`dcanvas::Canvas`]: crate::Canvas
#[derive(Debug, Clone)]
pub struct Canvas {
    width: f32,
    height: f32,
    state: State,
    stack: Vec<State>,
    path_elements: Vec<PathEl>,
}

impl Canvas {
    /// Creates a new [Vello] backend canvas with the given dimensions.
    ///
    /// [Vello]: vello
    pub fn new(width: f32, height: f32) -> Canvas {
        Canvas {
            width,
            height,
            state: State::new(),
            stack: vec![],
            path_elements: vec![],
        }
    }

    /// Sets the current canvas dimensions.
    pub fn set_size(&mut self, width: f32, height: f32) {
        self.width = width;
        self.height = height;
    }

    /// Gets the current canvas dimensions (width, height).
    pub fn get_size(&self) -> (f32, f32) {
        (self.width, self.height)
    }

    /// Associates the canvas with a [`vello::Scene`] for rendering.
    pub fn with_scene<'a>(&'a mut self, scene: &'a mut Scene) -> CanvasWithScene<'a> {
        CanvasWithScene {
            canvas: self,
            scene,
        }
    }
}

/// A temporary view combining canvas state with a [Vello] scene.
///
/// [`CanvasWithScene`] implements the shared [`dcanvas::Canvas`] trait and forwards
/// drawing commands into the provided [`vello::Scene`].
///
/// Created with [`Canvas::with_scene`] method.
///
/// [Vello]: vello
/// [`dcanvas::Canvas`]: crate::Canvas
pub struct CanvasWithScene<'a> {
    canvas: &'a mut Canvas,
    scene: &'a mut Scene,
}

impl CanvasWithScene<'_> {
    /// Returns a mutable reference to the underlying `Canvas` state.
    pub fn canvas(&mut self) -> &mut Canvas {
        self.canvas
    }

    /// Returns a mutable reference to the associated `vello::Scene`.
    pub fn scene(&mut self) -> &mut Scene {
        self.scene
    }

    fn create_new_layer_if_needed(&mut self) -> bool {
        let global_alpha_different =
            1.0 != self.canvas.state.global_alpha;
        let global_composite_operation_different = crate::CompositeOperation::default()
            != self.canvas.state.global_composite_operation;
        let create_new_layer = global_alpha_different || global_composite_operation_different;
        if create_new_layer {
            let clip = Rect::new(
                0.0,
                0.0,
                self.canvas.width as f64,
                self.canvas.height as f64,
            );
            let blend = BlendMode::from(self.canvas.state.global_composite_operation);
            self.scene.push_layer(
                Fill::NonZero,
                blend,
                self.canvas.state.global_alpha,
                Affine::IDENTITY,
                &clip,
            );
            true
        } else {
            false
        }
    }
}

impl crate::Canvas for CanvasWithScene<'_> {
    type Gradient = Gradient;
    type Pattern = Pattern;

    fn set_fill_style(&mut self, brush: crate::Brush<Self::Gradient, Self::Pattern>) {
        self.canvas.state.fill_style = brush;
    }

    fn get_fill_style(&self) -> crate::Brush<Self::Gradient, Self::Pattern> {
        self.canvas.state.fill_style.clone()
    }

    #[cfg(feature = "text")]
    fn set_font(&mut self, font: crate::text::Font) {
        todo!()
    }

    #[cfg(feature = "text")]
    fn get_font(&self) -> Result<crate::text::Font, crate::Error> {
        todo!()
    }

    fn set_global_alpha(&mut self, alpha: f32) {
        self.canvas.state.global_alpha = alpha;
    }

    fn get_global_alpha(&self) -> f32 {
        self.canvas.state.global_alpha
    }

    fn set_global_composite_operation(&mut self, operation: crate::CompositeOperation) {
        self.canvas.state.global_composite_operation = operation;
    }

    fn get_global_composite_operation(&self) -> crate::CompositeOperation {
        self.canvas.state.global_composite_operation
    }

    fn set_line_cap(&mut self, cap: crate::LineCap) {
        let cap = cap.into();
        self.canvas.state.stroke.start_cap = cap;
        self.canvas.state.stroke.end_cap = cap;
    }

    fn get_line_cap(&self) -> crate::LineCap {
        self.canvas.state.stroke.start_cap.into()
    }

    fn set_line_dash(&mut self, segments: &[f32]) {
        self.canvas.state.stroke.dash_pattern.clear();
        self.canvas
            .state
            .stroke
            .dash_pattern
            .extend(segments.iter().map(|value| *value as f64));
    }

    fn get_line_dash(&self) -> Vec<f32> {
        self.canvas
            .state
            .stroke
            .dash_pattern
            .iter()
            .map(|value| *value as f32)
            .collect()
    }

    fn set_line_dash_offset(&mut self, offset: f32) {
        self.canvas.state.stroke.dash_offset = offset as f64;
    }

    fn get_line_dash_offset(&self) -> f32 {
        self.canvas.state.stroke.dash_offset as f32
    }

    fn set_line_join(&mut self, join: crate::LineJoin) {
        self.canvas.state.stroke.join = join.into();
    }

    fn get_line_join(&self) -> crate::LineJoin {
        self.canvas.state.stroke.join.into()
    }

    fn set_line_width(&mut self, width: f32) {
        self.canvas.state.stroke.width = width as f64;
    }

    fn get_line_width(&self) -> f32 {
        self.canvas.state.stroke.width as f32
    }

    fn set_stroke_style(&mut self, brush: crate::Brush<Self::Gradient, Self::Pattern>) {
        self.canvas.state.stroke_style = brush;
    }

    fn get_stroke_style(&self) -> crate::Brush<Self::Gradient, Self::Pattern> {
        self.canvas.state.stroke_style.clone()
    }

    #[cfg(feature = "text")]
    fn set_text_alignment(&mut self, align: crate::text::Alignment) {
        todo!()
    }

    #[cfg(feature = "text")]
    fn get_text_alignment(&self) -> crate::text::Alignment {
        todo!()
    }

    #[cfg(feature = "text")]
    fn set_text_baseline(&mut self, baseline: crate::text::Baseline) {
        todo!()
    }

    #[cfg(feature = "text")]
    fn get_text_baseline(&self) -> crate::text::Baseline {
        todo!()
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
        append_arc_path(
            &mut self.canvas.path_elements,
            x as f64,
            y as f64,
            radius as f64,
            start_angle,
            end_angle,
            counter_clockwise,
        );
    }

    fn arc_to(&mut self, x1: f32, y1: f32, x2: f32, y2: f32, radius: f32) {
        if radius <= 0.0 {
            self.canvas
                .path_elements
                .push(PathEl::LineTo(Point::new(x2 as f64, y2 as f64)));
            return;
        }

        self.canvas
            .path_elements
            .push(PathEl::LineTo(Point::new(x1 as f64, y1 as f64)));
        self.canvas
            .path_elements
            .push(PathEl::LineTo(Point::new(x2 as f64, y2 as f64)));
    }

    fn begin_path(&mut self) {
        self.canvas.path_elements.clear();
    }

    fn bezier_curve_to(&mut self, cp1x: f32, cp1y: f32, cp2x: f32, cp2y: f32, x: f32, y: f32) {
        self.canvas.path_elements.push(PathEl::CurveTo(
            Point::new(cp1x as f64, cp1y as f64),
            Point::new(cp2x as f64, cp2y as f64),
            Point::new(x as f64, y as f64),
        ));
    }

    fn clear(&mut self) {
        self.scene.reset();
    }

    fn close_path(&mut self) {
        self.canvas.path_elements.push(PathEl::ClosePath);
    }

    fn create_linear_gradient(&mut self, x0: f32, y0: f32, x1: f32, y1: f32) -> Self::Gradient {
        Gradient {
            kind: GradientKind::Linear(LinearGradientPosition::new((x0, y0), (x1, y1))),
            ..Default::default()
        }
    }

    fn create_radial_gradient(
        &mut self,
        x0: f32,
        y0: f32,
        r0: f32,
        x1: f32,
        y1: f32,
        r1: f32,
    ) -> Result<Self::Gradient, crate::Error> {
        let point_0_finite = x0.is_finite() && y0.is_finite();
        let point_1_finite = x1.is_finite() && y1.is_finite();
        let radiuses_finite = r0.is_finite() && r1.is_finite();
        let values_finite = point_0_finite && point_1_finite && radiuses_finite;
        let radiuses_greater_than_0 = r0 >= 0.0 && r1 >= 0.0;
        if values_finite && radiuses_greater_than_0 {
            Ok(Gradient {
                kind: GradientKind::Radial(RadialGradientPosition::new_two_point(
                    (x0, y0),
                    r0,
                    (x1, y1),
                    r1,
                )),
                ..Default::default()
            })
        } else {
            Err(crate::Error::InvalidGradientArgument)
        }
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
        append_elliptic_arc_path(
            &mut self.canvas.path_elements,
            x as f64,
            y as f64,
            radius_x as f64,
            radius_y as f64,
            rotation,
            start_angle,
            end_angle,
            counter_clockwise,
        );
    }

    fn fill(&mut self) {
        let pop_layer = self.create_new_layer_if_needed();
        self.scene.fill(
            Fill::NonZero,
            self.canvas.state.transform,
            match &self.canvas.state.fill_style {
                crate::Brush::Color {
                    red,
                    green,
                    blue,
                    alpha,
                } => Brush::Solid(
                    AlphaColor::<Srgb>::new((*red, *green, *blue, *alpha).into()).into(),
                ),
                crate::Brush::Gradient(gradient) => Brush::Gradient(gradient),
                crate::Brush::Pattern(pattern) => todo!(),
            },
            None,
            &self.canvas.path_elements.as_slice(),
        );
        if pop_layer {
            self.scene.pop_layer();
        }
    }

    #[cfg(feature = "text")]
    fn fill_text(&mut self, text: &str, x: f32, y: f32) {
        todo!()
    }

    fn get_transform(&self) -> (f32, f32, f32, f32, f32, f32) {
        let [a, b, c, d, e, f] = self.canvas.state.transform.as_coeffs();
        (a as f32, b as f32, c as f32, d as f32, e as f32, f as f32)
    }

    fn line_to(&mut self, x: f32, y: f32) {
        self.canvas
            .path_elements
            .push(PathEl::LineTo(Point::new(x as f64, y as f64)));
    }

    #[cfg(feature = "text")]
    fn measure_text(&mut self, text: &str) -> crate::text::Metrics {
        todo!()
    }

    fn move_to(&mut self, x: f32, y: f32) {
        self.canvas
            .path_elements
            .push(PathEl::MoveTo(Point::new(x as f64, y as f64)));
    }

    fn quadratic_curve_to(&mut self, cpx: f32, cpy: f32, x: f32, y: f32) {
        self.canvas.path_elements.push(PathEl::QuadTo(
            Point::new(cpx as f64, cpy as f64),
            Point::new(x as f64, y as f64),
        ));
    }

    fn rectangle(&mut self, x: f32, y: f32, width: f32, height: f32) {
        let rectangle = Rect::new(x as f64, y as f64, (x + width) as f64, (y + height) as f64);
        self.canvas
            .path_elements
            .extend(rectangle.path_elements(0.1));
    }

    fn reset_transform(&mut self) {
        self.canvas.state.transform = Affine::IDENTITY;
    }

    fn restore(&mut self) {
        if let Some(state) = self.canvas.stack.pop() {
            self.canvas.state = state;
        }
    }

    fn rotate(&mut self, angle: f32) {
        self.canvas.state.transform = self.canvas.state.transform.pre_rotate(angle as f64);
    }

    fn rounded_rectangle(&mut self, x: f32, y: f32, width: f32, height: f32, radii: Radii) {
        let rounded_rectangle = RoundedRect::new(
            x as f64,
            y as f64,
            (x + width) as f64,
            (y + height) as f64,
            (
                radii.top_left_radius as f64,
                radii.top_right_radius as f64,
                radii.bottom_right_radius as f64,
                radii.bottom_left_radius as f64,
            ),
        );
        self.canvas
            .path_elements
            .extend(rounded_rectangle.path_elements(0.1));
    }

    fn save(&mut self) {
        self.canvas.stack.push(self.canvas.state.clone());
    }

    fn scale(&mut self, x: f32, y: f32) {
        self.canvas.state.transform = self
            .canvas
            .state
            .transform
            .pre_scale_non_uniform(x as f64, y as f64);
    }

    fn stroke(&mut self) {
        let pop_layer = self.create_new_layer_if_needed();
        self.scene.stroke(
            &self.canvas.state.stroke,
            self.canvas.state.transform,
            match &self.canvas.state.stroke_style {
                crate::Brush::Color {
                    red,
                    green,
                    blue,
                    alpha,
                } => Brush::Solid(
                    AlphaColor::<Srgb>::new((*red, *green, *blue, *alpha).into()).into(),
                ),
                crate::Brush::Gradient(gradient) => Brush::Gradient(gradient),
                crate::Brush::Pattern(pattern) => todo!(),
            },
            None,
            &self.canvas.path_elements.as_slice(),
        );
        if pop_layer {
            self.scene.pop_layer();
        }
    }

    #[cfg(feature = "text")]
    fn stroke_text(&mut self, text: &str, x: f32, y: f32) {
        todo!()
    }

    fn set_transform(&mut self, a: f32, b: f32, c: f32, d: f32, e: f32, f: f32) {
        self.canvas.state.transform =
            Affine::new([a as f64, b as f64, c as f64, d as f64, e as f64, f as f64]);
    }

    fn transform(&mut self, a: f32, b: f32, c: f32, d: f32, e: f32, f: f32) {
        self.canvas.state.transform = self.canvas.state.transform
            * Affine::new([a as f64, b as f64, c as f64, d as f64, e as f64, f as f64]);
    }

    fn translate(&mut self, x: f32, y: f32) {
        self.canvas.state.transform = self
            .canvas
            .state
            .transform
            .pre_translate(Vec2::new(x as f64, y as f64));
    }

    fn width(&self) -> f32 {
        self.canvas.width
    }

    fn height(&self) -> f32 {
        self.canvas.height
    }
}

fn append_arc_path(
    path: &mut Vec<PathEl>,
    cx: f64,
    cy: f64,
    radius: f64,
    start_angle: f32,
    end_angle: f32,
    counter_clockwise: bool,
) {
    if !radius.is_finite() || radius <= 0.0 {
        return;
    }

    let mut start = start_angle.to_radians() as f64;
    let mut end = end_angle.to_radians() as f64;
    if start == end {
        return;
    }

    if counter_clockwise {
        if end < start {
            end += std::f64::consts::PI * 2.0;
        }
    } else if end > start {
        end -= std::f64::consts::PI * 2.0;
    }

    let span = (end - start).abs();
    let segments = ((span / std::f64::consts::FRAC_PI_8).ceil() as usize).max(1);
    let mut points = Vec::with_capacity(segments + 1);
    for step in 0..=segments {
        let t = start + (end - start) * (step as f64 / segments as f64);
        points.push(Point::new(cx + radius * t.cos(), cy + radius * t.sin()));
    }

    if let Some(first) = points.first().cloned() {
        path.push(PathEl::MoveTo(first));
    }
    for point in points.into_iter().skip(1) {
        path.push(PathEl::LineTo(point));
    }
}

fn append_elliptic_arc_path(
    path: &mut Vec<PathEl>,
    cx: f64,
    cy: f64,
    radius_x: f64,
    radius_y: f64,
    rotation: f32,
    start_angle: f32,
    end_angle: f32,
    counter_clockwise: bool,
) {
    if !radius_x.is_finite() || !radius_y.is_finite() || radius_x <= 0.0 || radius_y <= 0.0 {
        return;
    }

    let mut start = start_angle.to_radians() as f64;
    let mut end = end_angle.to_radians() as f64;
    if start == end {
        return;
    }

    if counter_clockwise {
        if end < start {
            end += std::f64::consts::PI * 2.0;
        }
    } else if end > start {
        end -= std::f64::consts::PI * 2.0;
    }

    let span = (end - start).abs();
    let segments = ((span / std::f64::consts::FRAC_PI_8).ceil() as usize).max(1);
    let radians = rotation.to_radians() as f64;
    let sin = radians.sin();
    let cos = radians.cos();

    let mut points = Vec::with_capacity(segments + 1);
    for step in 0..=segments {
        let theta = start + (end - start) * (step as f64 / segments as f64);
        let x = radius_x * theta.cos();
        let y = radius_y * theta.sin();
        let rx = cx + x * cos - y * sin;
        let ry = cy + x * sin + y * cos;
        points.push(Point::new(rx, ry));
    }

    if let Some(first) = points.first().cloned() {
        path.push(PathEl::MoveTo(first));
    }
    for point in points.into_iter().skip(1) {
        path.push(PathEl::LineTo(point));
    }
}

impl From<crate::LineCap> for Cap {
    fn from(value: crate::LineCap) -> Self {
        match value {
            crate::LineCap::Butt => Cap::Butt,
            crate::LineCap::Round => Cap::Round,
            crate::LineCap::Square => Cap::Square,
        }
    }
}

impl From<Cap> for crate::LineCap {
    fn from(value: Cap) -> Self {
        match value {
            Cap::Butt => crate::LineCap::Butt,
            Cap::Round => crate::LineCap::Round,
            Cap::Square => crate::LineCap::Square,
        }
    }
}

impl From<crate::LineJoin> for Join {
    fn from(value: crate::LineJoin) -> Self {
        match value {
            crate::LineJoin::Miter => Join::Miter,
            crate::LineJoin::Round => Join::Round,
            crate::LineJoin::Bevel => Join::Bevel,
        }
    }
}

impl From<Join> for crate::LineJoin {
    fn from(value: Join) -> Self {
        match value {
            Join::Miter => crate::LineJoin::Miter,
            Join::Round => crate::LineJoin::Round,
            Join::Bevel => crate::LineJoin::Bevel,
        }
    }
}

impl From<crate::CompositeOperation> for BlendMode {
    fn from(value: crate::CompositeOperation) -> Self {
        let mut mode = BlendMode::default();
        match value {
            crate::CompositeOperation::SourceOver => mode.compose = Compose::SrcOver,
            crate::CompositeOperation::SourceIn => mode.compose = Compose::SrcIn,
            crate::CompositeOperation::SourceOut => mode.compose = Compose::SrcOut,
            crate::CompositeOperation::SourceAtop => mode.compose = Compose::SrcAtop,
            crate::CompositeOperation::DestinationOver => mode.compose = Compose::DestOver,
            crate::CompositeOperation::DestinationIn => mode.compose = Compose::DestIn,
            crate::CompositeOperation::DestinationOut => mode.compose = Compose::DestOut,
            crate::CompositeOperation::DestinationAtop => mode.compose = Compose::DestAtop,
            crate::CompositeOperation::Lighter => mode.compose = Compose::PlusLighter,
            crate::CompositeOperation::Copy => mode.compose = Compose::Copy,
            crate::CompositeOperation::Xor => mode.compose = Compose::Xor,
            crate::CompositeOperation::Multiply => mode.mix = Mix::Multiply,
            crate::CompositeOperation::Screen => mode.mix = Mix::Screen,
            crate::CompositeOperation::Overlay => mode.mix = Mix::Overlay,
            crate::CompositeOperation::Darken => mode.mix = Mix::Darken,
            crate::CompositeOperation::Lighten => mode.mix = Mix::Lighten,
            crate::CompositeOperation::ColorDodge => mode.mix = Mix::ColorDodge,
            crate::CompositeOperation::ColorBurn => mode.mix = Mix::ColorBurn,
            crate::CompositeOperation::HardLight => mode.mix = Mix::HardLight,
            crate::CompositeOperation::SoftLight => mode.mix = Mix::SoftLight,
            crate::CompositeOperation::Difference => mode.mix = Mix::Difference,
            crate::CompositeOperation::Exclusion => mode.mix = Mix::Exclusion,
            crate::CompositeOperation::Hue => mode.mix = Mix::Hue,
            crate::CompositeOperation::Saturation => mode.mix = Mix::Saturation,
            crate::CompositeOperation::Color => mode.mix = Mix::Color,
            crate::CompositeOperation::Luminosity => mode.mix = Mix::Luminosity,
        }
        mode
    }
}

/*impl crate::Canvas for CanvasWithScene<'_> {
    fn font(&mut self, font_family: &str, font_size: f32) {
        self.canvas.font_family.clear();
        self.canvas.font_family.push_str(font_family);
        self.canvas.font_size = font_size;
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
}*/

/*
/// Loads font data for use with the Vello backend text renderer.
///
/// The font is stored in a shared internal registry and referenced by the
/// `font_family` name supplied to [`Canvas::font`].
///
/// [`Canvas::font`]: crate::Canvas::font
pub fn load_font(font_family: &str, data: &[u8]) {
    let font_data = Arc::new(data.to_vec());
    let font = FontData::new(Blob::new(font_data), 0);
    FONTS.write().unwrap().insert(font_family.to_string(), font);
}

fn to_font_ref(font: &FontData) -> Option<FontRef<'_>> {
    let file_ref = FileRef::new(font.data.as_ref()).ok()?;
    match file_ref {
        FileRef::Font(font) => Some(font),
        FileRef::Collection(collection) => collection.get(font.index).ok(),
    }
}
*/
