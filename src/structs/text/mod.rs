//! Text-related structures, used for text rendering.

pub mod font;
use std::{fmt::Display, str::FromStr};

pub use font::Font;

use crate::{Error, Unsupported};

/// Text alignment options for canvas text rendering.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Alignment {
    /// Align text to the left.
    Left,

    /// Center text horizontally.
    Center,

    /// Align text to the right.
    Right,

    /// The text is aligned at the normal start of the line.
    #[default]
    Start,

    /// The text is aligned at the normal end of the line.
    End,
}

impl Display for Alignment {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Alignment::Left => write!(f, "left"),
            Alignment::Center => write!(f, "center"),
            Alignment::Right => write!(f, "right"),
            Alignment::Start => write!(f, "start"),
            Alignment::End => write!(f, "end"),
        }
    }
}

impl FromStr for Alignment {
    type Err = Error;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s {
            "left" => Ok(Alignment::Left),
            "center" => Ok(Alignment::Center),
            "right" => Ok(Alignment::Right),
            "start" => Ok(Alignment::Start),
            "end" => Ok(Alignment::End),
            _ => Err(Error::Unsupported(Unsupported::Alignment(s.to_string()))),
        }
    }
}

/// Represents the text baseline options for canvas text rendering.
/// 
/// See [CanvasRenderingContext2D.textBaseline](https://developer.mozilla.org/docs/Web/API/CanvasRenderingContext2D/textBaseline).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Baseline {
    /// The text baseline is the normal alphabetic baseline.
    #[default]
    Alphabetic,

    /// The text baseline is the top of the em square.
    Top,

    /// The text baseline is the hanging baseline.
    Hanging,

    /// The text baseline is the middle of the em square.
    Middle,

    /// The text baseline is the ideographic baseline.
    Ideographic,

    /// The text baseline is the bottom of the em square.
    Bottom,
}

impl Display for Baseline {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let baseline_str = match self {
            Baseline::Alphabetic => "alphabetic",
            Baseline::Top => "top",
            Baseline::Hanging => "hanging",
            Baseline::Middle => "middle",
            Baseline::Ideographic => "ideographic",
            Baseline::Bottom => "bottom",
        };
        write!(f, "{baseline_str}")
    }
}

impl FromStr for Baseline {
    type Err = Error;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s {
            "alphabetic" => Ok(Baseline::Alphabetic),
            "top" => Ok(Baseline::Top),
            "hanging" => Ok(Baseline::Hanging),
            "middle" => Ok(Baseline::Middle),
            "ideographic" => Ok(Baseline::Ideographic),
            "bottom" => Ok(Baseline::Bottom),
            _ => Err(Error::Unsupported(Unsupported::Baseline(s.to_string()))),
        }
    }
}

/// Represents the metrics of a text string, including its width and bounding box information.
/// 
/// See [TextMetrics](https://developer.mozilla.org/docs/Web/API/TextMetrics) for more details.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Metrics {
    /// Returns the width of a segment of inline text in pixels.
    /// It takes into account the current font of the context.
    pub width: f32,

    /// Distance parallel to the baseline from the alignment point to 
    /// the left side of the bounding rectangle of the given text, 
    /// in pixels; positive numbers indicating a distance going 
    /// left from the given alignment point.
    pub actual_bounding_box_left: f32,

    /// Distance from the alignment point to 
    /// the right side of the bounding rectangle of the given text, 
    /// in pixels. The distance is measured parallel to the baseline.
    pub actual_bounding_box_right: f32,

    /// Distance from the horizontal line indicated by 
    /// the text baseline attribute to the top of the highest bounding 
    /// rectangle of all the fonts used to render the text, in pixels.
    pub font_bounding_box_ascent: f32,

    /// Distance from the horizontal line indicated by 
    /// the text baseline attribute to the bottom of the bounding 
    /// rectangle of all the fonts used to render the text, in pixels.
    pub font_bounding_box_descent: f32,

    /// Distance from the horizontal line indicated by
    /// the text baseline attribute to the top of the bounding 
    /// rectangle used to render the text, in pixels.
    pub actual_bounding_box_ascent: f32,

    /// Distance from the horizontal line indicated by 
    /// the text baseline attribute to the bottom of the bounding 
    /// rectangle used to render the text, in pixels.
    pub actual_bounding_box_descent: f32,

    /// Distance from the horizontal line indicated by 
    /// the text baseline property to the hanging baseline 
    /// of the line box, in pixels.
    pub hanging_baseline: f32,

    /// Distance from the horizontal line indicated by 
    /// the text baseline property to the alphabetic baseline 
    /// of the line box, in pixels.
    pub alphabetic_baseline: f32,

    /// Distance from the horizontal line indicated by 
    /// the text baseline property to the ideographic baseline 
    /// of the line box, in pixels.
    pub ideographic_baseline: f32,
}
