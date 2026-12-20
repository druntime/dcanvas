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

#[cfg(feature = "text")]
mod text;
#[cfg(feature = "text")]
pub use text::{load_font, FontKey, FONTS};

use std::mem;

use vello::{
    kurbo::{
        Affine, BezPath, Cap, Join, PathEl, Point, Rect, RoundedRect, Shape as _, Stroke, Vec2,
    },
    peniko::{
        self,
        color::{AlphaColor, Srgb},
        BlendMode, Brush, ColorStop, Compose, Fill, Gradient, GradientKind, ImageBrushRef,
        ImageData, ImageSampler, LinearGradientPosition, Mix, RadialGradientPosition,
    },
    Scene,
};

use crate::Radii;

#[derive(Debug, Clone)]
struct State {
    global_alpha: f32,
    global_composite_operation: crate::CompositeOperation,
    shadow_color: (f32, f32, f32, f32),
    shadow_blur: f32,
    shadow_offset: (f32, f32),
    stroke: Stroke,
    stroke_style: crate::Brush<Gradient, Pattern>,
    fill_style: crate::Brush<Gradient, Pattern>,
    transform: Affine,
    clip: Vec<PathEl>,

    #[cfg(feature = "text")]
    text: text::State,
}

impl State {
    fn new() -> Self {
        State {
            global_alpha: 1.0,
            global_composite_operation: crate::CompositeOperation::default(),
            shadow_color: (0.0, 0.0, 0.0, 0.0),
            shadow_blur: 0.0,
            shadow_offset: (0.0, 0.0),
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
            clip: vec![],

            #[cfg(feature = "text")]
            text: text::State::default(),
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

/// A pattern for filling shapes with an image.
#[derive(Debug, Clone)]
pub struct Pattern {
    /// The image data to use for the pattern.
    pub image_data: ImageData,

    /// The sampler to use for the pattern.
    pub sampler: ImageSampler,

    /// The transform to apply to the pattern.
    pub transform: Affine,
}

impl Pattern {
    /// Creates a new pattern from the given image data.
    pub fn new(image_data: ImageData) -> Self {
        let sampler = ImageSampler {
            x_extend: peniko::Extend::Repeat,
            y_extend: peniko::Extend::Repeat,
            quality: peniko::ImageQuality::High,
            alpha: 1.0,
        };
        Pattern {
            image_data,
            sampler,
            transform: Affine::IDENTITY,
        }
    }
}

impl crate::Pattern for Pattern {
    fn set_transform(&mut self, a: f32, b: f32, c: f32, d: f32, e: f32, f: f32) {
        self.transform = Affine::new([a as f64, b as f64, c as f64, d as f64, e as f64, f as f64]);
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

    fn current_point(&self) -> Option<Point> {
        match self.path_elements.last()? {
            PathEl::MoveTo(p) | PathEl::LineTo(p) => Some(*p),
            PathEl::QuadTo(_, p) => Some(*p),
            PathEl::CurveTo(_, _, p) => Some(*p),
            PathEl::ClosePath => None,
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
        let global_alpha_different = 1.0 != self.canvas.state.global_alpha;
        let global_composite_operation_different =
            crate::CompositeOperation::default() != self.canvas.state.global_composite_operation;
        let has_clip = !self.canvas.state.clip.is_empty();
        let create_new_layer =
            global_alpha_different || global_composite_operation_different || has_clip;
        if create_new_layer {
            let blend = BlendMode::from(self.canvas.state.global_composite_operation);
            if has_clip {
                let clip = BezPath::from_vec(self.canvas.state.clip.clone());
                self.scene.push_layer(
                    Fill::NonZero,
                    blend,
                    self.canvas.state.global_alpha,
                    self.canvas.state.transform,
                    &clip,
                );
            } else {
                let clip = Rect::new(
                    0.0,
                    0.0,
                    self.canvas.width as f64,
                    self.canvas.height as f64,
                );
                self.scene.push_layer(
                    Fill::NonZero,
                    blend,
                    self.canvas.state.global_alpha,
                    Affine::IDENTITY,
                    &clip,
                );
            }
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
        self.canvas.state.text.font = font;
    }

    #[cfg(feature = "text")]
    fn get_font(&self) -> Result<crate::text::Font, crate::Error> {
        Ok(self.canvas.state.text.font.clone())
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

    fn set_shadow_blur(&mut self, blur: f32) {
        self.canvas.state.shadow_blur = blur;
        log::warn!("shadow blur is not currently supported by the Vello backend");
    }

    fn get_shadow_blur(&self) -> f32 {
        self.canvas.state.shadow_blur
    }

    fn set_shadow_color(&mut self, red: f32, green: f32, blue: f32, alpha: f32) {
        self.canvas.state.shadow_color = (red, green, blue, alpha);
    }

    fn get_shadow_color(&self) -> (f32, f32, f32, f32) {
        self.canvas.state.shadow_color
    }

    fn set_shadow_offset(&mut self, x: f32, y: f32) {
        self.canvas.state.shadow_offset = (x, y);
    }

    fn get_shadow_offset(&self) -> (f32, f32) {
        self.canvas.state.shadow_offset
    }

    fn set_stroke_style(&mut self, brush: crate::Brush<Self::Gradient, Self::Pattern>) {
        self.canvas.state.stroke_style = brush;
    }

    fn get_stroke_style(&self) -> crate::Brush<Self::Gradient, Self::Pattern> {
        self.canvas.state.stroke_style.clone()
    }

    #[cfg(feature = "text")]
    fn set_text_alignment(&mut self, align: crate::text::Alignment) {
        self.canvas.state.text.text_alignment = align;
    }

    #[cfg(feature = "text")]
    fn get_text_alignment(&self) -> crate::text::Alignment {
        self.canvas.state.text.text_alignment
    }

    #[cfg(feature = "text")]
    fn set_text_baseline(&mut self, baseline: crate::text::Baseline) {
        self.canvas.state.text.text_baseline = baseline;
    }

    #[cfg(feature = "text")]
    fn get_text_baseline(&self) -> crate::text::Baseline {
        self.canvas.state.text.text_baseline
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
        let (cx, cy, radius) = (x as f64, y as f64, radius as f64);
        let (start_angle, end_angle) = (start_angle as f64, end_angle as f64);
        const TAU: f64 = std::f64::consts::TAU;

        // Canvas semantics: compute the sweep in the requested direction.
        // A raw difference whose magnitude is >= TAU means "go all the way around".
        let raw_diff = if counter_clockwise {
            start_angle - end_angle
        } else {
            end_angle - start_angle
        };
        let sweep = if raw_diff.abs() >= TAU {
            TAU
        } else {
            raw_diff.rem_euclid(TAU)
        };

        let start_point = Point {
            x: cx + radius * start_angle.cos(),
            y: cy + radius * start_angle.sin(),
        };

        // Canvas connects the current point to the arc's start with a line;
        // if the path is empty, it starts a new subpath instead.
        self.canvas
            .path_elements
            .push(if self.canvas.path_elements.is_empty() {
                PathEl::MoveTo(start_point)
            } else {
                PathEl::LineTo(start_point)
            });

        if sweep == 0.0 {
            return;
        }

        let direction = if counter_clockwise { -1.0 } else { 1.0 };

        // Split into segments no larger than pi/2 so the Bézier fit stays accurate.
        let max_segment = std::f64::consts::FRAC_PI_2;
        let num_segments = (sweep / max_segment).ceil().max(1.0) as usize;
        let segment_angle = (sweep / num_segments as f64) * direction;

        let mut theta = start_angle;
        for _ in 0..num_segments {
            let next_theta = theta + segment_angle;
            let (c1, c2, end) = arc_segment_to_cubic(cx, cy, radius, theta, next_theta);
            self.canvas.path_elements.push(PathEl::CurveTo(c1, c2, end));
            theta = next_theta;
        }
    }

    fn arc_to(&mut self, x1: f32, y1: f32, x2: f32, y2: f32, radius: f32) {
        const EPS: f64 = 1e-9;
        const TAU: f64 = std::f64::consts::TAU;
        const FRAC_PI_2: f64 = std::f64::consts::FRAC_PI_2;

        let p1 = Point {
            x: x1 as f64,
            y: y1 as f64,
        };
        let p2 = Point {
            x: x2 as f64,
            y: y2 as f64,
        };
        let radius = radius as f64;

        // Per spec: with no current subpath, arcTo behaves like moveTo(x1, y1).
        let p0 = match self.canvas.current_point() {
            Some(p) => p,
            None => {
                self.canvas.path_elements.push(PathEl::MoveTo(p1));
                return;
            }
        };

        // Vectors from the corner p1 back to p0, and forward to p2.
        let v1 = (p0.x - p1.x, p0.y - p1.y);
        let v2 = (p2.x - p1.x, p2.y - p1.y);
        let len1 = v1.0.hypot(v1.1);
        let len2 = v2.0.hypot(v2.1);

        // Degenerate cases per spec: p0==p1, p1==p2, radius==0, or the three
        // points are collinear -> just draw a straight line to p1.
        let degenerate = len1 < EPS || len2 < EPS || radius <= 0.0 || {
            let u1 = (v1.0 / len1, v1.1 / len1);
            let u2 = (v2.0 / len2, v2.1 / len2);
            let dot = (u1.0 * u2.0 + u1.1 * u2.1).clamp(-1.0, 1.0);
            dot.abs() >= 1.0 - EPS
        };
        if degenerate {
            self.canvas.path_elements.push(PathEl::LineTo(p1));
            return;
        }

        let u1 = (v1.0 / len1, v1.1 / len1);
        let u2 = (v2.0 / len2, v2.1 / len2);

        // Half the interior angle p0-p1-p2.
        let dot = (u1.0 * u2.0 + u1.1 * u2.1).clamp(-1.0, 1.0);
        let half_theta = dot.acos() / 2.0;

        // Distance from the corner to each tangent point, and to the circle's center.
        let dist_to_tangent = radius / half_theta.tan();
        let dist_to_center = radius / half_theta.sin();

        let t1 = Point {
            x: p1.x + u1.0 * dist_to_tangent,
            y: p1.y + u1.1 * dist_to_tangent,
        };
        let t2 = Point {
            x: p1.x + u2.0 * dist_to_tangent,
            y: p1.y + u2.1 * dist_to_tangent,
        };

        // Center lies along the angle bisector.
        let bisector = (u1.0 + u2.0, u1.1 + u2.1);
        let bisector_len = bisector.0.hypot(bisector.1);
        let bisector = (bisector.0 / bisector_len, bisector.1 / bisector_len);
        let center = Point {
            x: p1.x + bisector.0 * dist_to_center,
            y: p1.y + bisector.1 * dist_to_center,
        };

        // Straight segment from the current point to the first tangent point.
        self.canvas.path_elements.push(PathEl::LineTo(t1));

        // The arc always takes the *shorter* way around (magnitude <= pi) —
        // that's the one that actually rounds the corner rather than the
        // long way round the far side of the circle.
        let angle1 = (t1.y - center.y).atan2(t1.x - center.x);
        let angle2 = (t2.y - center.y).atan2(t2.x - center.x);
        let ccw_diff = (angle2 - angle1).rem_euclid(TAU);
        let cw_diff = (angle1 - angle2).rem_euclid(TAU);
        let (sweep, direction) = if ccw_diff <= cw_diff {
            (ccw_diff, 1.0)
        } else {
            (cw_diff, -1.0)
        };

        // Same segmentation as `arc`, reusing the same cubic-fit helper.
        let num_segments = (sweep / FRAC_PI_2).ceil().max(1.0) as usize;
        let segment_angle = (sweep / num_segments as f64) * direction;

        let mut theta = angle1;
        for _ in 0..num_segments {
            let next = theta + segment_angle;
            let (c1, c2, end) = arc_segment_to_cubic(center.x, center.y, radius, theta, next);
            self.canvas.path_elements.push(PathEl::CurveTo(c1, c2, end));
            theta = next;
        }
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

    fn clip(&mut self) {
        let clip = mem::take(&mut self.canvas.path_elements);
        self.canvas.state.clip = clip;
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
        let (cx, cy) = (x as f64, y as f64);
        let (rx, ry) = (radius_x as f64, radius_y as f64);
        let rotation = rotation as f64;
        let (start_angle, end_angle) = (start_angle as f64, end_angle as f64);
        const TAU: f64 = std::f64::consts::TAU;

        // Affine map from unit-circle space to the final ellipse: scale by
        // (rx, ry), rotate by `rotation`, then translate to (cx, cy).
        let (sin_rot, cos_rot) = rotation.sin_cos();
        let transform = |p: Point| -> Point {
            let (sx, sy) = (p.x * rx, p.y * ry);
            Point {
                x: cx + sx * cos_rot - sy * sin_rot,
                y: cy + sx * sin_rot + sy * cos_rot,
            }
        };

        // Same sweep computation as `arc`.
        let raw_diff = if counter_clockwise {
            start_angle - end_angle
        } else {
            end_angle - start_angle
        };
        let sweep = if raw_diff.abs() >= TAU {
            TAU
        } else {
            raw_diff.rem_euclid(TAU)
        };

        let start_point = transform(Point {
            x: start_angle.cos(),
            y: start_angle.sin(),
        });

        self.canvas
            .path_elements
            .push(if self.canvas.path_elements.is_empty() {
                PathEl::MoveTo(start_point)
            } else {
                PathEl::LineTo(start_point)
            });

        if sweep == 0.0 {
            return;
        }

        let direction = if counter_clockwise { -1.0 } else { 1.0 };
        let max_segment = std::f64::consts::FRAC_PI_2;
        let num_segments = (sweep / max_segment).ceil().max(1.0) as usize;
        let segment_angle = (sweep / num_segments as f64) * direction;

        let mut theta = start_angle;
        for _ in 0..num_segments {
            let next_theta = theta + segment_angle;
            // Fit the cubic on the unit circle, then transform every point.
            let (c1, c2, end) = arc_segment_to_cubic(0.0, 0.0, 1.0, theta, next_theta);
            self.canvas.path_elements.push(PathEl::CurveTo(
                transform(c1),
                transform(c2),
                transform(end),
            ));
            theta = next_theta;
        }
    }

    fn fill(&mut self) {
        let pop_layer = self.create_new_layer_if_needed();
        if self.canvas.state.shadow_color.3 > 0.0 {
            let shadow_transform = self.canvas.state.transform.pre_translate(Vec2::new(
                self.canvas.state.shadow_offset.0 as f64,
                self.canvas.state.shadow_offset.1 as f64,
            ));
            let shadow_brush = Brush::Solid(AlphaColor::<Srgb>::new(
                self.canvas.state.shadow_color.into(),
            ));
            self.scene.fill(
                Fill::NonZero,
                shadow_transform,
                shadow_brush,
                None,
                &self.canvas.path_elements.as_slice(),
            );
        }

        let (brush, brush_transform) = convert_brush(&self.canvas.state.fill_style);
        self.scene.fill(
            Fill::NonZero,
            self.canvas.state.transform,
            brush,
            brush_transform,
            &self.canvas.path_elements.as_slice(),
        );
        if pop_layer {
            self.scene.pop_layer();
        }
    }

    #[cfg(feature = "text")]
    fn fill_text(&mut self, text: &str, x: f32, y: f32) {
        let pop_layer = self.create_new_layer_if_needed();
        if self.canvas.state.shadow_color.3 > 0.0 {
            let shadow_transform = self.canvas.state.transform.pre_translate(Vec2::new(
                self.canvas.state.shadow_offset.0 as f64,
                self.canvas.state.shadow_offset.1 as f64,
            ));
            let shadow_brush = Brush::Solid(AlphaColor::<Srgb>::new(
                self.canvas.state.shadow_color.into(),
            ));
            text::fill_text(
                &self.canvas.state.text,
                self.scene,
                shadow_brush,
                shadow_transform,
                None,
                text,
                x,
                y,
            );
        }

        let (brush, brush_transform) = convert_brush(&self.canvas.state.fill_style);
        text::fill_text(
            &self.canvas.state.text,
            self.scene,
            brush,
            self.canvas.state.transform,
            brush_transform,
            text,
            x,
            y,
        );
        if pop_layer {
            self.scene.pop_layer();
        }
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
        text::measure_text(&self.canvas.state.text, text)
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
        if self.canvas.state.shadow_color.3 > 0.0 {
            let shadow_transform = self.canvas.state.transform.pre_translate(Vec2::new(
                self.canvas.state.shadow_offset.0 as f64,
                self.canvas.state.shadow_offset.1 as f64,
            ));
            let shadow_brush = Brush::Solid(AlphaColor::<Srgb>::new(
                self.canvas.state.shadow_color.into(),
            ));
            self.scene.stroke(
                &self.canvas.state.stroke,
                shadow_transform,
                shadow_brush,
                None,
                &self.canvas.path_elements.as_slice(),
            );
        }

        let (brush, brush_transform) = convert_brush(&self.canvas.state.stroke_style);
        self.scene.stroke(
            &self.canvas.state.stroke,
            self.canvas.state.transform,
            brush,
            brush_transform,
            &self.canvas.path_elements.as_slice(),
        );
        if pop_layer {
            self.scene.pop_layer();
        }
    }

    #[cfg(feature = "text")]
    fn stroke_text(&mut self, text: &str, x: f32, y: f32) {
        let pop_layer = self.create_new_layer_if_needed();
        if self.canvas.state.shadow_color.3 > 0.0 {
            let shadow_transform = self.canvas.state.transform.pre_translate(Vec2::new(
                self.canvas.state.shadow_offset.0 as f64,
                self.canvas.state.shadow_offset.1 as f64,
            ));
            let shadow_brush = Brush::Solid(AlphaColor::<Srgb>::new(
                self.canvas.state.shadow_color.into(),
            ));
            text::stroke_text(
                &self.canvas.state.text,
                self.scene,
                shadow_brush,
                &self.canvas.state.stroke,
                shadow_transform,
                None,
                text,
                x,
                y,
            );
        }

        let (brush, brush_transform) = convert_brush(&self.canvas.state.stroke_style);
        text::stroke_text(
            &self.canvas.state.text,
            self.scene,
            brush,
            &self.canvas.state.stroke,
            self.canvas.state.transform,
            brush_transform,
            text,
            x,
            y,
        );
        if pop_layer {
            self.scene.pop_layer();
        }
    }

    fn set_transform(&mut self, a: f32, b: f32, c: f32, d: f32, e: f32, f: f32) {
        self.canvas.state.transform =
            Affine::new([a as f64, b as f64, c as f64, d as f64, e as f64, f as f64]);
    }

    fn transform(&mut self, a: f32, b: f32, c: f32, d: f32, e: f32, f: f32) {
        self.canvas.state.transform *=
            Affine::new([a as f64, b as f64, c as f64, d as f64, e as f64, f as f64]);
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

fn convert_brush<'a>(
    brush: &'a crate::Brush<Gradient, Pattern>,
) -> (Brush<ImageBrushRef<'a>, &'a Gradient>, Option<Affine>) {
    match brush {
        crate::Brush::Color {
            red,
            green,
            blue,
            alpha,
        } => (
            Brush::Solid(AlphaColor::<Srgb>::new(
                (*red, *green, *blue, *alpha).into(),
            )),
            None,
        ),
        crate::Brush::Gradient(gradient) => (Brush::Gradient(gradient), None),
        crate::Brush::Pattern(pattern) => (
            Brush::Image(ImageBrushRef {
                image: &pattern.image_data,
                sampler: pattern.sampler,
            }),
            Some(pattern.transform),
        ),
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

/// Approximates a circular arc segment (must be <= ~pi/2 for good accuracy)
/// with a single cubic Bézier, using the standard 4/3*tan(alpha/4) control
/// point distance.
fn arc_segment_to_cubic(
    cx: f64,
    cy: f64,
    radius: f64,
    theta1: f64,
    theta2: f64,
) -> (Point, Point, Point) {
    let alpha = theta2 - theta1;
    let k = (4.0 / 3.0) * (alpha / 4.0).tan();

    let (sin1, cos1) = theta1.sin_cos();
    let (sin2, cos2) = theta2.sin_cos();

    let p1 = Point {
        x: cx + radius * cos1,
        y: cy + radius * sin1,
    };
    let p2 = Point {
        x: cx + radius * cos2,
        y: cy + radius * sin2,
    };

    // Tangent direction at each endpoint is (-sin, cos); scale by k*radius.
    let c1 = Point {
        x: p1.x - k * radius * sin1,
        y: p1.y + k * radius * cos1,
    };
    let c2 = Point {
        x: p2.x + k * radius * sin2,
        y: p2.y - k * radius * cos2,
    };

    (c1, c2, p2)
}
