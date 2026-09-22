use std::fmt::Display;

/// An error type for the `dcanvas` crate.
#[derive(Debug, Clone, PartialEq)]
pub enum Error {
    /// An error indicating that an invalid argument was passed to gradient function.
    InvalidGradientArgument,

    /// An error indicating that a feature is not supported.
    Unsupported(Unsupported),
}

impl Display for Error {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Error::InvalidGradientArgument => write!(f, "invalid gradient argument passed",),
            Error::Unsupported(unsupported) => write!(f, "{unsupported}"),
        }
    }
}

impl std::error::Error for Error {}

/// An enum representing various unsupported features in the `dcanvas` crate or the backend implementation.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Unsupported {
    /// An error indicating that a given CSS color is unsupported.
    CssColor(csscolorparser::ParseColorError),

    /// An error indicating that a given CSS font string is unsupported.
    FontString {
        /// Error details message.
        details: String,
    },

    /// An error indicating that a given composite operation is unsupported.
    CompositeOperation(String),

    /// An error indicating that a given line cap value is unsupported.
    LineCap(String),

    /// An error indicating that a given line join value is unsupported.
    LineJoin(String),

    /// An error indicating that a given text alignment value is unsupported.
    Alignment(String),

    /// An error indicating that a given baseline value is unsupported.
    Baseline(String),

    /// An error indicating that a given repetition format is unsupported.
    RepetitionFormat(String),
}

impl Display for Unsupported {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Unsupported::CssColor(error) => write!(f, "unsupported CSS color - {error}"),
            Unsupported::FontString { details } => {
                write!(f, "unsupported font string - {details}")
            }
            Unsupported::CompositeOperation(operation) => {
                write!(f, "unsupported composite operation - \"{operation}\"")
            }
            Unsupported::LineCap(line_cap) => {
                write!(f, "unsupported line cap - \"{line_cap}\"")
            }
            Unsupported::LineJoin(line_join) => {
                write!(f, "unsupported line join - \"{line_join}\"")
            }
            Unsupported::Alignment(align) => {
                write!(f, "unsupported text alignment - \"{align}\"")
            }
            Unsupported::Baseline(baseline) => {
                write!(f, "unsupported text baseline - \"{baseline}\"")
            }
            Unsupported::RepetitionFormat(format) => {
                write!(f, "unsupported repetition format - \"{format}\"")
            }
        }
    }
}
