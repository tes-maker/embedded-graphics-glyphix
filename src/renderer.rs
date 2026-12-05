//! Low-level text rendering algorithms.
//!
//! This module provides the core rendering functions that power the `Text` and `Character`
//! drawables. It handles the actual unpacking and drawing of bitmap glyphs.

use embedded_graphics::{
    draw_target::DrawTarget,
    pixelcolor::PixelColor,
    prelude::*,
    primitives::Rectangle,
    Pixel,
};

use crate::font::Font;

fn draw_char_in_bounds<D, C>(
    target: &mut D,
    bounds: Rectangle,
    ch: char,
    position: Point,
    font: &Font,
    text_color: C,
    background_color: Option<C>,
) -> Result<u32, D::Error>
where
    D: DrawTarget<Color = C>,
    C: PixelColor,
{
    let Some(entry) = font.get_glyph(ch) else {
        return Ok(0);
    };

    let bytes_per_row = (entry.width as usize).saturating_add(7) / 8;
    let glyph_bytes = font.glyph_data(entry);

    let pixels = (0..font.max_height).flat_map(|row| {
        let row_offset = (row as usize).saturating_mul(bytes_per_row);

        (0..entry.width).filter_map(move |col| {
            let byte_index = row_offset + (col as usize / 8);
            let byte = *glyph_bytes.get(byte_index)?;
            let bit_index = 7 - (col % 8);
            let is_set = (byte & (1 << bit_index)) != 0;

            let pixel_point = Point::new(
                position.x.saturating_add(col as i32),
                position.y.saturating_add(row as i32),
            );

            if !bounds.contains(pixel_point) {
                return None;
            }

            if is_set {
                Some(Pixel(pixel_point, text_color))
            } else {
                background_color.map(|bg_color| Pixel(pixel_point, bg_color))
            }
        })
    });

    target.draw_iter(pixels)?;
    Ok(entry.width as u32)
}

/// Render a single character at `position` (top-left).
pub fn draw_char<D, C>(
    target: &mut D,
    ch: char,
    position: Point,
    font: &Font,
    text_color: C,
    background_color: Option<C>,
) -> Result<u32, D::Error>
where
    D: DrawTarget<Color = C>,
    C: PixelColor,
{
    let bounds = target.bounding_box();
    draw_char_in_bounds(target, bounds, ch, position, font, text_color, background_color)
}

/// Render a string starting at `position` (top-left) with optional tracking.
pub fn draw_str<D, C>(
    target: &mut D,
    text: &str,
    position: Point,
    font: &Font,
    text_color: C,
    background_color: Option<C>,
    tracking: i32,
) -> Result<Point, D::Error>
where
    D: DrawTarget<Color = C>,
    C: PixelColor,
{
    let bounds = target.bounding_box();
    let mut cursor = position;

    for c in text.chars() {
        let width = draw_char_in_bounds(
            target,
            bounds,
            c,
            cursor,
            font,
            text_color,
            background_color,
        )?;
        cursor.x = cursor.x.saturating_add(width as i32).saturating_add(tracking);
    }

    Ok(cursor)
}