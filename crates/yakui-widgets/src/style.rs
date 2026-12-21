use std::borrow::Cow;

use yakui_core::geometry::Color;

use crate::auto_builders;
use crate::font::FontSelection;

/// Specifies the width of the font.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum FontWidth {
    UltraCondensed,
    ExtraCondensed,
    Condensed,
    SemiCondensed,
    #[default]
    Normal,
    SemiExpanded,
    Expanded,
    ExtraExpanded,
    UltraExpanded,
}

impl FontWidth {
    /// Returns a numeric representation of a width.
    #[inline]
    pub fn to_number(self) -> u16 {
        match self {
            FontWidth::UltraCondensed => 1,
            FontWidth::ExtraCondensed => 2,
            FontWidth::Condensed => 3,
            FontWidth::SemiCondensed => 4,
            FontWidth::Normal => 5,
            FontWidth::SemiExpanded => 6,
            FontWidth::Expanded => 7,
            FontWidth::ExtraExpanded => 8,
            FontWidth::UltraExpanded => 9,
        }
    }
}

impl From<cosmic_text::Stretch> for FontWidth {
    fn from(value: cosmic_text::Stretch) -> Self {
        match value {
            cosmic_text::Stretch::UltraCondensed => FontWidth::UltraCondensed,
            cosmic_text::Stretch::ExtraCondensed => FontWidth::ExtraCondensed,
            cosmic_text::Stretch::Condensed => FontWidth::Condensed,
            cosmic_text::Stretch::SemiCondensed => FontWidth::SemiCondensed,
            cosmic_text::Stretch::Normal => FontWidth::Normal,
            cosmic_text::Stretch::SemiExpanded => FontWidth::SemiExpanded,
            cosmic_text::Stretch::Expanded => FontWidth::Expanded,
            cosmic_text::Stretch::ExtraExpanded => FontWidth::ExtraExpanded,
            cosmic_text::Stretch::UltraExpanded => FontWidth::UltraExpanded,
        }
    }
}

impl From<FontWidth> for cosmic_text::Stretch {
    fn from(value: FontWidth) -> Self {
        match value {
            FontWidth::UltraCondensed => cosmic_text::Stretch::UltraCondensed,
            FontWidth::ExtraCondensed => cosmic_text::Stretch::ExtraCondensed,
            FontWidth::Condensed => cosmic_text::Stretch::Condensed,
            FontWidth::SemiCondensed => cosmic_text::Stretch::SemiCondensed,
            FontWidth::Normal => cosmic_text::Stretch::Normal,
            FontWidth::SemiExpanded => cosmic_text::Stretch::SemiExpanded,
            FontWidth::Expanded => cosmic_text::Stretch::Expanded,
            FontWidth::ExtraExpanded => cosmic_text::Stretch::ExtraExpanded,
            FontWidth::UltraExpanded => cosmic_text::Stretch::UltraExpanded,
        }
    }
}

/// Specifies the style of the font (i.e. italic, oblique).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash)]
pub enum FontStyle {
    /// A face that is neither italic not obliqued.
    #[default]
    Normal,
    /// A form that is generally cursive in nature.
    Italic,
    /// A typically-sloped version of the regular face.
    Oblique,
}

impl From<cosmic_text::Style> for FontStyle {
    fn from(value: cosmic_text::Style) -> Self {
        match value {
            cosmic_text::Style::Normal => Self::Normal,
            cosmic_text::Style::Italic => Self::Italic,
            cosmic_text::Style::Oblique => Self::Oblique,
        }
    }
}

impl From<FontStyle> for cosmic_text::Style {
    fn from(value: FontStyle) -> Self {
        match value {
            FontStyle::Normal => Self::Normal,
            FontStyle::Italic => Self::Italic,
            FontStyle::Oblique => Self::Oblique,
        }
    }
}

/// Specifies the weight of glyphs in the font, their degree of blackness or stroke thickness.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct FontWeight(pub u16);

impl Default for FontWeight {
    #[inline]
    fn default() -> FontWeight {
        FontWeight::NORMAL
    }
}

impl FontWeight {
    /// Thin weight (100), the thinnest value.
    pub const THIN: FontWeight = FontWeight(100);
    /// Extra light weight (200).
    pub const EXTRA_LIGHT: FontWeight = FontWeight(200);
    /// Light weight (300).
    pub const LIGHT: FontWeight = FontWeight(300);
    /// Normal (400).
    pub const NORMAL: FontWeight = FontWeight(400);
    /// Medium weight (500, higher than normal).
    pub const MEDIUM: FontWeight = FontWeight(500);
    /// Semibold weight (600).
    pub const SEMIBOLD: FontWeight = FontWeight(600);
    /// Bold weight (700).
    pub const BOLD: FontWeight = FontWeight(700);
    /// Extra-bold weight (800).
    pub const EXTRA_BOLD: FontWeight = FontWeight(800);
    /// Black weight (900), the thickest value.
    pub const BLACK: FontWeight = FontWeight(900);
}

impl From<cosmic_text::Weight> for FontWeight {
    fn from(value: cosmic_text::Weight) -> Self {
        Self(value.0)
    }
}

impl From<FontWeight> for cosmic_text::Weight {
    fn from(value: FontWeight) -> Self {
        Self(value.0)
    }
}

/// Specifies the family of the font.
#[derive(Debug, Clone, Default, PartialEq, Eq, Hash)]
pub enum FontFamily {
    /// The font with the specified name.
    Name(Cow<'static, str>),
    Serif,
    #[default]
    SansSerif,
    Cursive,
    Fantasy,
    Monospace,
}

impl<'a> From<cosmic_text::Family<'a>> for FontFamily {
    fn from(value: cosmic_text::Family) -> Self {
        match value {
            cosmic_text::Family::Name(s) => Self::Name(s.to_string().into()),
            cosmic_text::Family::Serif => Self::Serif,
            cosmic_text::Family::SansSerif => Self::SansSerif,
            cosmic_text::Family::Cursive => Self::Cursive,
            cosmic_text::Family::Fantasy => Self::Fantasy,
            cosmic_text::Family::Monospace => Self::Monospace,
        }
    }
}

/// Specifies which font to be used for a piece of text.
#[derive(Debug, Clone, Default, PartialEq, Eq, Hash)]
pub struct FontKey {
    pub family: FontFamily,
    pub stretch: FontWidth,
    pub style: FontStyle,
    pub weight: FontWeight,
}

/// Specifies the height of a line of text.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum LineHeight {
    /// A multiple of the font size.
    Ratio(f32),
    /// A fixed height in logical pixels.
    Px(f32),
}

impl Default for LineHeight {
    fn default() -> Self {
        Self::Ratio(1.2)
    }
}

impl LineHeight {
    /// Returns the line height in logical pixels for the given font size.
    pub fn resolve(self, font_size: f32) -> f32 {
        match self {
            Self::Ratio(ratio) => font_size * ratio,
            Self::Px(px) => px,
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct TextStyle {
    pub font_size: f32,
    pub font: FontKey,
    pub line_height: LineHeight,
    pub color: Color,
    pub align: TextAlignment,
}

auto_builders!(TextStyle {
    font_size: f32,
    font: FontKey,
    line_height: LineHeight,
    color: Color,
    align: TextAlignment,
});

impl Default for TextStyle {
    fn default() -> Self {
        Self {
            font_size: 14.0,
            font: FontKey::default(),
            line_height: LineHeight::default(),
            color: Color::WHITE,
            align: TextAlignment::Start,
        }
    }
}

impl TextStyle {
    pub fn label() -> Self {
        Self {
            ..Default::default()
        }
    }

    /// Returns the line height in logical pixels.
    pub fn resolve_line_height(&self) -> f32 {
        self.line_height.resolve(self.font_size)
    }

    pub fn to_metrics(&self, scale_factor: f32) -> cosmic_text::Metrics {
        cosmic_text::Metrics::new(
            self.font_size * scale_factor,
            self.resolve_line_height() * scale_factor,
        )
    }
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash)]
pub enum UnderlineStyle {
    #[default]
    None,
    Single,
    Double,
}

impl From<UnderlineStyle> for cosmic_text::UnderlineStyle {
    fn from(value: UnderlineStyle) -> Self {
        match value {
            UnderlineStyle::None => Self::None,
            UnderlineStyle::Single => Self::Single,
            UnderlineStyle::Double => Self::Double,
        }
    }
}

#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct TextDecoration {
    pub underline: UnderlineStyle,
    pub underline_color: Option<Color>,
    pub strikethrough: bool,
    pub strikethrough_color: Option<Color>,
    pub overline: bool,
    pub overline_color: Option<Color>,
}

auto_builders!(TextDecoration {
    underline: UnderlineStyle,
    underline_color: Option<Color>,
    strikethrough: bool,
    strikethrough_color: Option<Color>,
    overline: bool,
    overline_color: Option<Color>,
});

impl From<TextDecoration> for cosmic_text::TextDecoration {
    fn from(value: TextDecoration) -> Self {
        Self {
            underline: value.underline.into(),
            underline_color_opt: value.underline_color.map(to_cosmic_color),
            strikethrough: value.strikethrough,
            strikethrough_color_opt: value.strikethrough_color.map(to_cosmic_color),
            overline: value.overline,
            overline_color_opt: value.overline_color.map(to_cosmic_color),
        }
    }
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct TextSpan {
    pub text: Cow<'static, str>,
    pub family: Option<FontFamily>,
    pub weight: Option<FontWeight>,
    pub font_style: Option<FontStyle>,
    pub stretch: Option<FontWidth>,
    pub font_size: Option<f32>,
    pub line_height: Option<LineHeight>,
    pub color: Option<Color>,
    pub decoration: TextDecoration,
}

auto_builders!(TextSpan {
    family: Option<FontFamily>,
    weight: Option<FontWeight>,
    font_style: Option<FontStyle>,
    stretch: Option<FontWidth>,
    font_size: Option<f32>,
    line_height: Option<LineHeight>,
    color: Option<Color>,
    decoration: TextDecoration,
});

impl TextSpan {
    pub fn new<S: Into<Cow<'static, str>>>(text: S) -> Self {
        Self {
            text: text.into(),
            ..Default::default()
        }
    }

    pub fn bold(self) -> Self {
        self.weight(FontWeight::BOLD)
    }

    pub fn italic(self) -> Self {
        self.font_style(FontStyle::Italic)
    }

    /// Returns the font key for this span, falling back to `parent` for anything the span doesn't set.
    pub fn resolve_font_key(&self, parent: &FontKey) -> FontKey {
        FontKey {
            family: self.family.clone().unwrap_or_else(|| parent.family.clone()),
            stretch: self.stretch.unwrap_or(parent.stretch),
            style: self.font_style.unwrap_or(parent.style),
            weight: self.weight.unwrap_or(parent.weight),
        }
    }

    pub fn to_metrics(&self, parent_style: &TextStyle, scale_factor: f32) -> cosmic_text::Metrics {
        let font_size = self.font_size.unwrap_or(parent_style.font_size);
        let line_height = self
            .line_height
            .unwrap_or(parent_style.line_height)
            .resolve(font_size);

        cosmic_text::Metrics::new(font_size * scale_factor, line_height * scale_factor)
    }

    pub fn to_attrs<'a>(
        &self,
        fonts: &'a FontSelection,
        parent_style: &TextStyle,
        scale_factor: f32,
    ) -> cosmic_text::Attrs<'a> {
        let mut attrs = fonts
            .get_cosmic_attrs(&self.resolve_font_key(&parent_style.font))
            .metrics(self.to_metrics(parent_style, scale_factor));

        if let Some(color) = self.color {
            attrs = attrs.color(to_cosmic_color(color));
        }

        attrs.text_decoration = self.decoration.into();
        attrs
    }
}

pub(crate) fn to_cosmic_color(color: Color) -> cosmic_text::Color {
    cosmic_text::Color::rgba(color.r, color.g, color.b, color.a)
}

pub(crate) fn from_cosmic_color(color: cosmic_text::Color) -> Color {
    let [r, g, b, a] = color.as_rgba();
    Color::rgba(r, g, b, a)
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TextAlignment {
    Start,
    Center,
    End,
}

impl From<TextAlignment> for Option<cosmic_text::Align> {
    fn from(value: TextAlignment) -> Self {
        match value {
            TextAlignment::Start => None,
            TextAlignment::Center => Some(cosmic_text::Align::Center),
            TextAlignment::End => Some(cosmic_text::Align::End),
        }
    }
}
