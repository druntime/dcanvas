use std::{fmt::Display, str::FromStr};

use crate::{Error, Unsupported};

#[cfg(feature = "text")]
pub mod text;

/// Represents a brush for filling/stroking shapes on a canvas.
#[derive(Debug, Clone, Copy)]
pub enum Brush<Gradient, Pattern> {
    /// Represents a solid color brush.
    Color {
        /// Red component of the color (0.0 to 1.0).
        red: f32,

        /// Green component of the color (0.0 to 1.0).
        green: f32,

        /// Blue component of the color (0.0 to 1.0).
        blue: f32,
        
        /// Alpha component of the color (0.0 to 1.0).  
        alpha: f32,
    },

    /// Represents a gradient brush.
    Gradient(Gradient),

    /// Represents a pattern brush.
    Pattern(Pattern),
}

impl<Gradient, Pattern> From<(f32, f32, f32, f32)> for Brush<Gradient, Pattern> {
    fn from((red, green, blue, alpha): (f32, f32, f32, f32)) -> Self {
        Brush::Color {
            red,
            green,
            blue,
            alpha,
        }
    }
}

impl<Gradient, Pattern> From<(f32, f32, f32)> for Brush<Gradient, Pattern> {
    fn from((red, green, blue): (f32, f32, f32)) -> Self {
        Brush::Color {
            red,
            green,
            blue,
            alpha: 1.0,
        }
    }
}

impl<Gradient, Pattern> FromStr for Brush<Gradient, Pattern> {
    type Err = Error;

    fn from_str(css_string: &str) -> Result<Self, Self::Err> {
        csscolorparser::parse(css_string)
            .map(|color| Brush::Color {
                red: color.r as f32,
                green: color.g as f32,
                blue: color.b as f32,
                alpha: color.a as f32,
            })
            .map_err(|error| Error::Unsupported(Unsupported::CssColor(error)))
    }
}

/// Rounded rectangle corner radii.
///
/// This type is used by the shared canvas interface for drawing rounded rectangles
/// with per-corner radius support.
#[derive(Debug, Clone, Copy)]
pub struct Radii {
    /// Radius for the top-left corner.
    pub top_left_radius: f32,

    /// Radius for the top-right corner.
    pub top_right_radius: f32,

    /// Radius for the bottom-right corner.
    pub bottom_right_radius: f32,

    /// Radius for the bottom-left corner.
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

/// The type of compositing operation to apply when drawing new shapes.
///
/// See [CanvasRenderingContext2D.globalCompositeOperation](https://developer.mozilla.org/docs/Web/API/CanvasRenderingContext2D/globalCompositeOperation).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum CompositeOperation {
    /// This is the default setting and draws new shapes on top of the existing canvas content.
    #[default]
    SourceOver,

    /// The new shape is drawn only where both the new shape and the destination canvas overlap.
    /// Everything else is made transparent.
    SourceIn,

    /// The new shape is drawn where it doesn't overlap the existing canvas content.
    SourceOut,

    /// The new shape is only drawn where it overlaps the existing canvas content.
    SourceAtop,

    /// New shapes are drawn behind the existing canvas content.
    DestinationOver,

    /// The existing canvas content is kept where both the new shape and existing canvas content overlap.
    /// Everything else is made transparent.
    DestinationIn,

    /// The existing content is kept where it doesn't overlap the new shape.
    DestinationOut,

    /// The existing canvas is only kept where it overlaps the new shape.
    /// The new shape is drawn behind the canvas content.
    DestinationAtop,

    /// Where both shapes overlap, the color is determined by adding color values.
    Lighter,

    /// Only the new shape is shown.
    Copy,

    /// Shapes are made transparent where both overlap and drawn normal everywhere else.
    Xor,

    /// The pixels of the top layer are multiplied with the corresponding pixels of the bottom layer.
    /// A darker picture is the result.
    Multiply,

    /// The pixels are inverted, multiplied, and inverted again.
    /// A lighter picture is the result (opposite of [CompositeOperation::Multiply])
    Screen,

    /// A combination of [CompositeOperation::Multiply] and [CompositeOperation::Screen].
    /// Dark parts on the base layer become darker, and light parts become lighter.
    Overlay,

    /// Retains the darkest pixels of both layers.
    Darken,

    /// Retains the lightest pixels of both layers.
    Lighten,

    /// Divides the bottom layer by the inverted top layer.
    ColorDodge,

    /// Divides the inverted bottom layer by the top layer, and then inverts the result.
    ColorBurn,

    /// Like [CompositeOperation::Overlay], a combination of [CompositeOperation::Multiply] and [CompositeOperation::Screen] —
    /// but instead with the top layer and bottom layer swapped.
    HardLight,

    /// A softer version of [CompositeOperation::HardLight].
    /// Pure black or white does not result in pure black or white.
    SoftLight,

    /// Subtracts the bottom layer from the top layer — or the other way round —
    /// to always get a positive value.
    Difference,

    /// Like [CompositeOperation::Difference], but with lower contrast.
    Exclusion,

    /// Preserves the luma and chroma of the bottom layer, while adopting the hue of the top layer.
    Hue,

    /// Preserves the luma and hue of the bottom layer, while adopting the chroma of the top layer.
    Saturation,

    /// Preserves the luma of the bottom layer, while adopting the hue and chroma of the top layer.
    Color,

    /// Preserves the hue and chroma of the bottom layer, while adopting the luma of the top layer.
    Luminosity,
}

impl Display for CompositeOperation {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let operation_str = match self {
            CompositeOperation::SourceOver => "source-over",
            CompositeOperation::SourceIn => "source-in",
            CompositeOperation::SourceOut => "source-out",
            CompositeOperation::SourceAtop => "source-atop",
            CompositeOperation::DestinationOver => "destination-over",
            CompositeOperation::DestinationIn => "destination-in",
            CompositeOperation::DestinationOut => "destination-out",
            CompositeOperation::DestinationAtop => "destination-atop",
            CompositeOperation::Lighter => "lighter",
            CompositeOperation::Copy => "copy",
            CompositeOperation::Xor => "xor",
            CompositeOperation::Multiply => "multiply",
            CompositeOperation::Screen => "screen",
            CompositeOperation::Overlay => "overlay",
            CompositeOperation::Darken => "darken",
            CompositeOperation::Lighten => "lighten",
            CompositeOperation::ColorDodge => "color-dodge",
            CompositeOperation::ColorBurn => "color-burn",
            CompositeOperation::HardLight => "hard-light",
            CompositeOperation::SoftLight => "soft-light",
            CompositeOperation::Difference => "difference",
            CompositeOperation::Exclusion => "exclusion",
            CompositeOperation::Hue => "hue",
            CompositeOperation::Saturation => "saturation",
            CompositeOperation::Color => "color",
            CompositeOperation::Luminosity => "luminosity",
        };
        write!(f, "{operation_str}")
    }
}

impl FromStr for CompositeOperation {
    type Err = Error;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s {
            "source-over" => Ok(CompositeOperation::SourceOver),
            "source-in" => Ok(CompositeOperation::SourceIn),
            "source-out" => Ok(CompositeOperation::SourceOut),
            "source-atop" => Ok(CompositeOperation::SourceAtop),
            "destination-over" => Ok(CompositeOperation::DestinationOver),
            "destination-in" => Ok(CompositeOperation::DestinationIn),
            "destination-out" => Ok(CompositeOperation::DestinationOut),
            "destination-atop" => Ok(CompositeOperation::DestinationAtop),
            "lighter" => Ok(CompositeOperation::Lighter),
            "copy" => Ok(CompositeOperation::Copy),
            "xor" => Ok(CompositeOperation::Xor),
            "multiply" => Ok(CompositeOperation::Multiply),
            "screen" => Ok(CompositeOperation::Screen),
            "overlay" => Ok(CompositeOperation::Overlay),
            "darken" => Ok(CompositeOperation::Darken),
            "lighten" => Ok(CompositeOperation::Lighten),
            "color-dodge" => Ok(CompositeOperation::ColorDodge),
            "color-burn" => Ok(CompositeOperation::ColorBurn),
            "hard-light" => Ok(CompositeOperation::HardLight),
            "soft-light" => Ok(CompositeOperation::SoftLight),
            "difference" => Ok(CompositeOperation::Difference),
            "exclusion" => Ok(CompositeOperation::Exclusion),
            "hue" => Ok(CompositeOperation::Hue),
            "saturation" => Ok(CompositeOperation::Saturation),
            "color" => Ok(CompositeOperation::Color),
            "luminosity" => Ok(CompositeOperation::Luminosity),
            _ => Err(Error::Unsupported(Unsupported::CompositeOperation(
                s.to_string(),
            ))),
        }
    }
}

/// The style of line endings for strokes.
///
/// See [CanvasRenderingContext2D.lineCap](https://developer.mozilla.org/docs/Web/API/CanvasRenderingContext2D/lineCap).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum LineCap {
    /// The ends of lines are squared off at the endpoints. Default value.
    #[default]
    Butt,

    /// The ends of lines are rounded.
    Round,

    /// The ends of lines are squared off by adding a box with an equal
    /// width and half the height of the line's thickness.
    Square,
}

impl Display for LineCap {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let cap_str = match self {
            LineCap::Butt => "butt",
            LineCap::Round => "round",
            LineCap::Square => "square",
        };
        write!(f, "{cap_str}")
    }
}

impl FromStr for LineCap {
    type Err = Error;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s {
            "butt" => Ok(LineCap::Butt),
            "round" => Ok(LineCap::Round),
            "square" => Ok(LineCap::Square),
            _ => Err(Error::Unsupported(Unsupported::LineCap(s.to_string()))),
        }
    }
}

/// The style of line joins for strokes.
///
/// See [CanvasRenderingContext2D.lineJoin](https://developer.mozilla.org/docs/Web/API/CanvasRenderingContext2D/lineJoin).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum LineJoin {
    /// Rounds off the corners of a shape by filling an additional sector of disc centered at the common endpoint of connected segments.
    /// The radius for these rounded corners is equal to the line width.
    Round,

    /// Fills an additional triangular area between the common endpoint of connected segments,
    /// and the separate outside rectangular corners of each segment.
    Bevel,

    /// Connected segments are joined by extending their outside edges to connect at a single point,
    /// with the effect of filling an additional lozenge-shaped area. Default value.
    #[default]
    Miter,
}

impl Display for LineJoin {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let join_str = match self {
            LineJoin::Round => "round",
            LineJoin::Bevel => "bevel",
            LineJoin::Miter => "miter",
        };
        write!(f, "{join_str}")
    }
}

impl FromStr for LineJoin {
    type Err = Error;
    
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s {
            "round" => Ok(LineJoin::Round),
            "bevel" => Ok(LineJoin::Bevel),
            "miter" => Ok(LineJoin::Miter),
            _ => Err(Error::Unsupported(Unsupported::LineJoin(s.to_string()))),
        }
    }
}
