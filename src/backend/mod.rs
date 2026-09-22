//! Backend modules for different rendering targets.

#[cfg(all(feature = "html", target_arch = "wasm32"))]
pub mod html;

#[cfg(feature = "vello")]
pub mod vello;
