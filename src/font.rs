use embedded_graphics::{
    draw_target::DrawTarget,
    geometry::{AnchorPoint, Point, Size},
    pixelcolor::PixelColor,
    prelude::OriginDimensions,
    Drawable,
};

use crate::renderer;

/// Trait for types that support anchoring.
pub trait WithAnchor: Sized {
    /// Set the anchor point for positioning this object.
    fn with_anchor(self, anchor: AnchorPoint) -> Self;
}

/// Trait for font styles in `embedded-graphics-glyphix`.
///
/// Provides a uniform interface for measuring text dimensions and drawing
/// anchored or centered text across style types.
pub trait GlyphixTextStyle<C: PixelColor> {
    /// Measure the bounding box size (`Size`) of `text`.
    fn measure_text(&self, text: &str) -> Size;

    /// Draw `text` positioned relative to `position` using `anchor`.
    fn draw_text_anchored<D: DrawTarget<Color = C>>(
        &self,
        target: &mut D,
        text: &str,
        position: Point,
        anchor: AnchorPoint,
    ) -> Result<(), D::Error>;

    /// Draw `text` centered at `center`.
    fn draw_text_centered<D: DrawTarget<Color = C>>(
        &self,
        target: &mut D,
        text: &str,
        center: Point,
    ) -> Result<(), D::Error> {
        self.draw_text_anchored(target, text, center, AnchorPoint::Center)
    }
}

/// A bitmap font definition.
#[derive(Debug, Clone, Copy)]
pub struct Font {
    /// Lookup table mapping characters to glyph metadata.
    pub lookup_table: &'static [GlyphEntry],
    /// Packed bitmap data for all glyphs.
    pub data: &'static [u8],
    /// First character code supported by this font.
    pub ascii_begin: u32,
    /// Last character code supported by this font.
    pub ascii_end: u32,
    /// Maximum height of glyphs in this font (in pixels).
    pub max_height: u8,
    /// Whether this font uses proportional widths (vs monospace).
    #[allow(dead_code)]
    pub proportional_width: bool,
}

/// Metadata for a single glyph in a font.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct GlyphEntry {
    /// Width of this glyph in pixels.
    pub width: u8,
    /// Byte offset in font data where this glyph's bitmap starts.
    pub offset: u16,
}

/// A drawable text string with configurable positioning and styling.
#[derive(Debug, Clone, Copy)]
pub struct Text<'a, C> {
    text: &'a str,
    position: Point,
    font: &'a Font,
    color: C,
    background_color: Option<C>,
    anchor: AnchorPoint,
    tracking: i32,
}

/// A single drawable character with configurable positioning.
#[derive(Debug, Clone, Copy)]
pub struct Character<'a, C> {
    ch: char,
    position: Point,
    font: &'a Font,
    color: C,
    background_color: Option<C>,
    anchor: AnchorPoint,
}

/// Reusable style wrapper (`Font` + color + optional background/tracking)
/// designed for UI components such as keyboards, buttons, and input fields.
#[derive(Debug, Clone, Copy)]
pub struct GlyphixStyle<'a, C: PixelColor> {
    pub font: &'a Font,
    pub color: C,
    pub background_color: Option<C>,
    pub tracking: i32,
}

fn anchor_top_left(anchor: AnchorPoint, position: Point, size: Size) -> Point {
    let w = size.width as i32;
    let h = size.height as i32;

    let x = match anchor {
        AnchorPoint::TopLeft | AnchorPoint::CenterLeft | AnchorPoint::BottomLeft => position.x,
        AnchorPoint::TopCenter | AnchorPoint::Center | AnchorPoint::BottomCenter => {
            position.x - (w / 2)
        }
        AnchorPoint::TopRight | AnchorPoint::CenterRight | AnchorPoint::BottomRight => {
            position.x - w
        }
    };

    let y = match anchor {
        AnchorPoint::TopLeft | AnchorPoint::TopCenter | AnchorPoint::TopRight => position.y,
        AnchorPoint::CenterLeft | AnchorPoint::Center | AnchorPoint::CenterRight => {
            position.y - (h / 2)
        }
        AnchorPoint::BottomLeft | AnchorPoint::BottomCenter | AnchorPoint::BottomRight => {
            position.y - h
        }
    };

    Point::new(x, y)
}

impl Font {
    /// Create a new font definition.
    pub const fn new(
        lookup_table: &'static [GlyphEntry],
        data: &'static [u8],
        ascii_begin: u32,
        ascii_end: u32,
        max_height: u8,
        proportional_width: bool,
    ) -> Self {
        Self {
            lookup_table,
            data,
            ascii_begin,
            ascii_end,
            max_height,
            proportional_width,
        }
    }

    /// Get the glyph metadata for a character.
    #[inline]
    pub fn get_glyph(&self, c: char) -> Option<&GlyphEntry> {
        let code = c as u32;
        if code >= self.ascii_begin && code <= self.ascii_end {
            let index = (code - self.ascii_begin) as usize;
            self.lookup_table.get(index)
        } else {
            None
        }
    }

    /// Get the bitmap data for a glyph safely without panicking on out-of-bounds offsets.
    pub fn glyph_data(&self, entry: &GlyphEntry) -> &[u8] {
        let start = entry.offset as usize;
        let bytes_per_row = (entry.width as usize).saturating_add(7) / 8;
        let len = bytes_per_row.saturating_mul(self.max_height as usize);
        let end = start.saturating_add(len);
        self.data.get(start..end).unwrap_or(&[])
    }

    /// Measure the pixel width of a text string with optional tracking.
    pub fn measure_str(&self, text: &str, tracking: i32) -> u32 {
        let mut total_width: i32 = 0;
        let mut count = 0;

        for c in text.chars() {
            if let Some(entry) = self.get_glyph(c) {
                total_width = total_width.saturating_add(entry.width as i32 + tracking);
                count += 1;
            }
        }

        if count > 0 && tracking > 0 {
            total_width -= tracking;
        }

        total_width.max(0) as u32
    }

    /// Measure the full bounding box (`Size`) of a text string.
    pub fn measure_size(&self, text: &str, tracking: i32) -> Size {
        Size::new(self.measure_str(text, tracking), self.max_height as u32)
    }
}

impl<'a, C> Text<'a, C>
where
    C: PixelColor,
{
    pub fn new(text: &'a str, position: Point, font: &'a Font, color: C) -> Self {
        Self {
            text,
            position,
            font,
            color,
            background_color: None,
            anchor: AnchorPoint::TopLeft,
            tracking: 0,
        }
    }

    pub fn with_background_color(mut self, color: C) -> Self {
        self.background_color = Some(color);
        self
    }

    pub fn with_tracking(mut self, tracking: i32) -> Self {
        self.tracking = tracking;
        self
    }
}

impl<'a, C: PixelColor> WithAnchor for Text<'a, C> {
    fn with_anchor(mut self, anchor: AnchorPoint) -> Self {
        self.anchor = anchor;
        self
    }
}

impl<'a, C> OriginDimensions for Text<'a, C>
where
    C: PixelColor,
{
    fn size(&self) -> Size {
        self.font.measure_size(self.text, self.tracking)
    }
}

impl<'a, C> Drawable for Text<'a, C>
where
    C: PixelColor,
{
    type Color = C;
    type Output = ();

    fn draw<D>(&self, target: &mut D) -> Result<Self::Output, D::Error>
    where
        D: DrawTarget<Color = Self::Color>,
    {
        let top_left = anchor_top_left(self.anchor, self.position, self.size());
        renderer::draw_str(
            target,
            self.text,
            top_left,
            self.font,
            self.color,
            self.background_color,
            self.tracking,
        )?;
        Ok(())
    }
}

impl<'a, C> Character<'a, C>
where
    C: PixelColor,
{
    pub fn new(ch: char, position: Point, font: &'a Font, color: C) -> Self {
        Self {
            ch,
            position,
            font,
            color,
            background_color: None,
            anchor: AnchorPoint::TopLeft,
        }
    }

    pub fn with_background_color(mut self, color: C) -> Self {
        self.background_color = Some(color);
        self
    }
}

impl<'a, C: PixelColor> WithAnchor for Character<'a, C> {
    fn with_anchor(mut self, anchor: AnchorPoint) -> Self {
        self.anchor = anchor;
        self
    }
}

impl<'a, C> OriginDimensions for Character<'a, C>
where
    C: PixelColor,
{
    fn size(&self) -> Size {
        let w = self.font.get_glyph(self.ch).map_or(0, |g| g.width as u32);
        Size::new(w, self.font.max_height as u32)
    }
}

impl<'a, C> Drawable for Character<'a, C>
where
    C: PixelColor,
{
    type Color = C;
    type Output = ();

    fn draw<D>(&self, target: &mut D) -> Result<Self::Output, D::Error>
    where
        D: DrawTarget<Color = Self::Color>,
    {
        if self.font.get_glyph(self.ch).is_none() {
            return Ok(());
        }

        let top_left = anchor_top_left(self.anchor, self.position, self.size());
        renderer::draw_char(
            target,
            self.ch,
            top_left,
            self.font,
            self.color,
            self.background_color,
        )?;
        Ok(())
    }
}

impl<'a, C: PixelColor> GlyphixStyle<'a, C> {
    pub const fn new(font: &'a Font, color: C) -> Self {
        Self {
            font,
            color,
            background_color: None,
            tracking: 0,
        }
    }

    pub const fn with_color(mut self, color: C) -> Self {
        self.color = color;
        self
    }

    pub const fn with_background_color(mut self, color: C) -> Self {
        self.background_color = Some(color);
        self
    }

    pub const fn without_background(mut self) -> Self {
        self.background_color = None;
        self
    }

    pub const fn with_tracking(mut self, tracking: i32) -> Self {
        self.tracking = tracking;
        self
    }

    pub fn measure(&self, text: &str) -> Size {
        self.font.measure_size(text, self.tracking)
    }

    pub fn draw_anchored<D: DrawTarget<Color = C>>(
        &self,
        target: &mut D,
        text: &str,
        position: Point,
        anchor: AnchorPoint,
    ) -> Result<(), D::Error> {
        let mut drawable = Text::new(text, position, self.font, self.color)
            .with_anchor(anchor)
            .with_tracking(self.tracking);
        if let Some(bg) = self.background_color {
            drawable = drawable.with_background_color(bg);
        }
        drawable.draw(target)
    }

    pub fn draw_centered<D: DrawTarget<Color = C>>(
        &self,
        target: &mut D,
        text: &str,
        center: Point,
    ) -> Result<(), D::Error> {
        self.draw_anchored(target, text, center, AnchorPoint::Center)
    }
}

impl<'a, C: PixelColor> GlyphixTextStyle<C> for GlyphixStyle<'a, C> {
    fn measure_text(&self, text: &str) -> Size {
        self.measure(text)
    }

    fn draw_text_anchored<D: DrawTarget<Color = C>>(
        &self,
        target: &mut D,
        text: &str,
        position: Point,
        anchor: AnchorPoint,
    ) -> Result<(), D::Error> {
        self.draw_anchored(target, text, position, anchor)
    }
}