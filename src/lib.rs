#![warn(missing_docs)]
#![cfg_attr(docsrs, feature(doc_cfg))]

//! dcanvas provides a unified canvas rendering interface for multiple backends.
//!
//! The crate is intentionally modeled after the 
//! [HTML Canvas 2D API](https://developer.mozilla.org/docs/Web/API/Canvas_API). 
//! This allows consumers to write drawing logic generically 
//! against [`Canvas`] trait which is implemented by multiple backends.

pub mod backend;

mod error;
pub use error::*;

mod structs;
pub use structs::*;

mod traits;
pub use traits::*;
