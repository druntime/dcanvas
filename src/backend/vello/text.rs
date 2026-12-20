use std::{
    collections::HashMap,
    sync::{Arc, LazyLock, RwLock},
};

use skrifa::{
    instance::{LocationRef, Size},
    raw::FileRef,
    FontRef, GlyphId, MetadataProvider as _,
};
use vello::{
    kurbo::{Affine, Stroke},
    peniko::{Blob, BrushRef, Fill, FontData},
    Glyph, Scene,
};

use crate::text::{self, font};

/// A key for identifying a font in the global registry.
#[derive(Debug, PartialEq, Eq, Hash)]
pub struct FontKey {
    /// The font family name (e.g., "Arial").
    pub family: String,

    /// The font style (e.g., normal, italic).
    pub style: font::Style,

    /// The font weight (e.g., normal, bold).
    pub weight: font::Weight,
}

/// A global registry of loaded fonts.
pub static FONTS: LazyLock<RwLock<HashMap<FontKey, Arc<FontData>>>> =
    LazyLock::new(|| RwLock::new(HashMap::new()));

#[derive(Debug, Clone, Default)]
pub(super) struct State {
    pub font: text::Font,
    pub text_alignment: text::Alignment,
    pub text_baseline: text::Baseline,
}

/// Loads font data for use with the Vello backend text renderer.
///
/// The font is stored in a shared internal registry.
pub fn load_font(
    data: &[u8],
    font_family: &str,
    style: Option<font::Style>,
    weight: Option<font::Weight>,
) {
    let font_key = FontKey {
        family: font_family.to_string(),
        style: style.unwrap_or_default(),
        weight: weight.unwrap_or_default(),
    };
    let font_data = Arc::new(data.to_vec());
    let font = Arc::new(FontData::new(Blob::new(font_data), 0));
    FONTS.write().unwrap().insert(font_key, font);
}

fn to_font_ref(font: &FontData) -> FontRef<'_> {
    let file_ref =
        FileRef::new(font.data.as_ref()).expect("loaded font data is not a valid font file");
    match file_ref {
        FileRef::Font(font) => font,
        FileRef::Collection(collection) => collection
            .get(font.index)
            .expect("no fonts available in collection"),
    }
}

struct GlyphRun {
    glyphs: Vec<Glyph>,
    metrics: text::Metrics,
}

pub(super) fn measure_text(state: &State, text: &str) -> text::Metrics {
    let font_data = find_font(&state.font);
    let font_ref = to_font_ref(&font_data);
    layout(&font_ref, state, text, 0.0, 0.0, true).metrics
}

#[allow(clippy::too_many_arguments)]
pub(super) fn fill_text<'a>(
    state: &State,
    scene: &'a mut Scene,
    brush: impl Into<BrushRef<'a>>,
    transform: Affine,
    brush_transform: Option<Affine>,
    text: &str,
    x: f32,
    y: f32,
) {
    let font_data = find_font(&state.font);
    let font_ref = to_font_ref(&font_data);

    let run = layout(&font_ref, state, text, x, y, false);
    if run.glyphs.is_empty() {
        return;
    }

    scene
        .draw_glyphs(&font_data)
        .font_size(state.font.size)
        .brush(brush)
        .brush_transform(brush_transform)
        .transform(transform)
        .draw(Fill::NonZero, run.glyphs.into_iter());
}

#[allow(clippy::too_many_arguments)]
pub(super) fn stroke_text<'a>(
    state: &State,
    scene: &'a mut Scene,
    brush: impl Into<BrushRef<'a>>,
    stroke: &Stroke,
    transform: Affine,
    brush_transform: Option<Affine>,
    text: &str,
    x: f32,
    y: f32,
) {
    let font_data = find_font(&state.font);
    let font_ref = to_font_ref(&font_data);

    let run = layout(&font_ref, state, text, x, y, false);
    if run.glyphs.is_empty() {
        return;
    }

    scene
        .draw_glyphs(&font_data)
        .font_size(state.font.size)
        .brush(brush)
        .brush_transform(brush_transform)
        .transform(transform)
        .draw(stroke, run.glyphs.into_iter());
}

fn find_font(font: &text::Font) -> Arc<FontData> {
    let key = FontKey {
        family: font.family.clone(),
        style: font.style,
        weight: font.weight,
    };
    FONTS.read().unwrap().get(&key).cloned().unwrap_or_else(|| {
        panic!(
            "font not loaded: family = {:?}, style = {:?}, weight = {:?} \
             (call `load_font` before measuring/drawing text with it)",
            font.family, font.style, font.weight
        )
    })
}

fn layout(
    font_ref: &FontRef<'_>,
    State {
        font,
        text_alignment,
        text_baseline,
    }: &State,
    text: &str,
    x: f32,
    y: f32,
    only_measure: bool,
) -> GlyphRun {
    let size = Size::new(font.size);
    let location = LocationRef::default();

    let charmap = font_ref.charmap();
    let glyph_metrics = font_ref.glyph_metrics(size, location);
    let font_metrics = font_ref.metrics(size, location);

    // Lay glyphs out relative to a local origin (0, 0) first; the alignment
    // point (x, y) is applied afterwards as a uniform shift, since it takes
    // the total width to compute the horizontal offset.
    let mut glyphs = Vec::with_capacity(text.chars().count());
    let mut pen_x = 0.0;

    for ch in text.chars() {
        let glyph_id: GlyphId = charmap.map(ch).unwrap_or_default();
        let advance = glyph_metrics.advance_width(glyph_id).unwrap_or(0.0);

        if !only_measure {
            glyphs.push(Glyph {
                id: glyph_id.to_u32(),
                x: pen_x,
                y: 0.0,
            });
        }

        pen_x += advance;
    }

    let width = pen_x.max(0.0);
    let ascent = font_metrics.ascent;
    let descent = font_metrics.descent.abs();

    let dx = horizontal_offset(*text_alignment, width);
    let dy = baseline_offset(*text_baseline, ascent, descent);

    for glyph in &mut glyphs {
        glyph.x += x + dx;
        glyph.y = y + dy;
    }

    GlyphRun {
        glyphs,
        metrics: text::Metrics {
            width,
            actual_bounding_box_left: -dx,
            actual_bounding_box_right: width + dx,
            font_bounding_box_ascent: ascent - dy,
            font_bounding_box_descent: descent + dy,
            actual_bounding_box_ascent: ascent - dy,
            actual_bounding_box_descent: descent + dy,
        },
    }
}

fn horizontal_offset(alignment: text::Alignment, width: f32) -> f32 {
    match alignment {
        // Text direction isn't tracked here, so `Start`/`End` are treated as
        // left-to-right (same as `Left`/`Right`).
        text::Alignment::Left | text::Alignment::Start => 0.0,
        text::Alignment::Right | text::Alignment::End => -width,
        text::Alignment::Center => -width / 2.0,
    }
}

fn baseline_offset(baseline: text::Baseline, ascent: f32, descent: f32) -> f32 {
    match baseline {
        text::Baseline::Alphabetic => 0.0,
        text::Baseline::Top => ascent,
        text::Baseline::Bottom => -descent,
        text::Baseline::Middle => (ascent - descent) / 2.0,

        // `Hanging` and `Ideographic` have no exact metric available from the font
        // tables read here (that requires an OpenType `BASE` table, which isn't
        // parsed), so they use the same fallback ratios browser engines fall back
        // to when a font lacks one: hanging ≈ 80% of the ascent, ideographic ≈ the
        // descent.
        text::Baseline::Hanging => ascent * 0.8,
        text::Baseline::Ideographic => -descent,
    }
}
