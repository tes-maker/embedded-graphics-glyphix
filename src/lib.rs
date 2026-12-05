#![no_std]
#![doc = include_str!("../README.md")]

//! # embedded-graphics-glyphix
//!
//! A lightweight bitmap font rendering library for `embedded-graphics`.
//!
//! ## Quick Start
//!
//! ```ignore
//! use embedded_graphics::geometry::{AnchorPoint, Point};
//! use embedded_graphics_glyphix::{Font, GlyphixStyle, Text, WithAnchor};
//!
//! // Create a font from pre-compiled bitmap data
//! let font = Font::new(&LOOKUP_TABLE, &FONT_DATA, 32, 126, 8, true);
//!
//! // Render text with center anchor
//! let text = Text::new("Hello", Point::new(64, 32), &font, color)
//!     .with_anchor(AnchorPoint::Center);
//! target.draw(&text)?;
//!
//! // Or use a reusable style for UI components
//! let style = GlyphixStyle::new(&font, color);
//! let _size = style.measure("Hello");
//! ```

pub mod font;
pub mod renderer;

pub use font::{
    Character, Font, GlyphEntry, GlyphixStyle, GlyphixTextStyle, Text, WithAnchor,
};