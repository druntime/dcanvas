//! Font-related structures, used for text rendering.

use std::{fmt::Display, str::FromStr};

use crate::{Error, Unsupported};

/// Represents a font used for text rendering.
/// 
/// See [font CSS property](https://developer.mozilla.org/docs/Web/CSS/font).
#[derive(Debug, Clone, PartialEq)]
pub struct Font {
    /// The font family name (e.g., "Arial", "Times New Roman").
    pub family: String,

    /// The font size in pixels.
    pub size: f32,

    /// The font style (e.g., normal, italic, oblique).
    pub style: Style,

    /// The font weight (e.g., normal, bold, bolder, lighter, or a numeric value).
    pub weight: Weight,
}

impl Default for Font {
    fn default() -> Self {
        Font {
            family: "sans-serif".to_string(),
            size: 16.0,
            style: Style::Normal,
            weight: Weight::Normal,
        }
    }
}

impl Display for Font {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        if self.style != Default::default() {
            write!(f, "{} ", self.style)?;
        }

        if self.weight != Default::default() {
            write!(f, "{} ", self.weight)?;
        }

        write!(f, "{}px {}", self.size, self.family)
    }
}

impl FromStr for Font {
    type Err = Error;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let parts: Vec<&str> = s.split_whitespace().collect();

        if parts.len() == 2 {
            let size = parse_font_size(parts[0])?;
            let family = parts[1].to_string();

            Ok(Font {
                family,
                size,
                ..Default::default()
            })
        } else if parts.len() == 3 {
            let size = parse_font_size(parts[1])?;
            let family = parts[2].to_string();
            if let Ok(style) = Style::from_str(parts[0]) {
                Ok(Font {
                    family,
                    size,
                    style,
                    ..Default::default()
                })
            } else if let Ok(weight) = Weight::from_str(parts[0]) {
                Ok(Font {
                    family,
                    size,
                    weight,
                    ..Default::default()
                })
            } else {
                Err(Error::Unsupported(Unsupported::FontString {
                    details: format!("\"{s}\" is not a supported font string"),
                }))
            }
        } else if parts.len() == 4 {
            let style = Style::from_str(parts[0])?;
            let weight = Weight::from_str(parts[1])?;
            let size = parse_font_size(parts[2])?;
            let family = parts[3].to_string();

            Ok(Font {
                family,
                size,
                style,
                weight,
            })
        } else {
            Err(Error::Unsupported(Unsupported::FontString {
                details: format!("\"{s}\" is not a supported font string"),
            }))
        }
    }
}

/// Represents the font style (normal, italic, oblique).
/// 
/// See [font-style CSS property](https://developer.mozilla.org/docs/Web/CSS/font-style).
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub enum Style {
    /// The font style is normal.
    #[default]
    Normal,

    /// The font style is italic.
    Italic,

    /// The font style is oblique.
    Oblique,
}

impl Display for Style {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Style::Normal => write!(f, "normal"),
            Style::Italic => write!(f, "italic"),
            Style::Oblique => write!(f, "oblique"),
        }
    }
}

impl FromStr for Style {
    type Err = Error;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s {
            "normal" => Ok(Style::Normal),
            "italic" => Ok(Style::Italic),
            "oblique" => Ok(Style::Oblique),
            _ => Err(Error::Unsupported(Unsupported::FontString {
                details: format!("\"{s}\" is not a supported font style"),
            })),
        }
    }
}

/// Represents the font weight (normal, bold, bolder, lighter, or a numeric value).
/// 
/// See [font-weight CSS property](https://developer.mozilla.org/docs/Web/CSS/font-weight).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Weight {
    /// The font weight is normal.
    #[default]
    Normal,

    /// The font weight is bold.
    Bold,

    /// The font weight is bolder than the parent element.
    Bolder,

    /// The font weight is lighter than the parent element.
    Lighter,

    /// The font weight is a numeric value (100, 200, ..., 900).
    Number(u16),
}

impl Display for Weight {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Weight::Normal => write!(f, "normal"),
            Weight::Bold => write!(f, "bold"),
            Weight::Bolder => write!(f, "bolder"),
            Weight::Lighter => write!(f, "lighter"),
            Weight::Number(n) => write!(f, "{n}"),
        }
    }
}

impl FromStr for Weight {
    type Err = Error;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s {
            "normal" => Ok(Weight::Normal),
            "bold" => Ok(Weight::Bold),
            "bolder" => Ok(Weight::Bolder),
            "lighter" => Ok(Weight::Lighter),
            _ => {
                if let Ok(num) = s.parse::<u16>() {
                    Ok(Weight::Number(num))
                } else {
                    Err(Error::Unsupported(Unsupported::FontString {
                        details: format!("\"{s}\" is not a supported font weight"),
                    }))
                }
            }
        }
    }
}

fn parse_font_size(size_str: &str) -> Result<f32, Error> {
    size_str
        .strip_suffix("px")
        .and_then(|stripped| stripped.parse::<f32>().ok())
        .ok_or_else(|| {
            Error::Unsupported(Unsupported::FontString {
                details: format!("\"{size_str}\" is not a supported font size"),
            })
        })
}
