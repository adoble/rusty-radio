pub const SYMBOLS_FONT: ::embedded_graphics::mono_font::MonoFont = ::embedded_graphics::mono_font::MonoFont {
    image: ::embedded_graphics::image::ImageRaw::new(
        include_bytes!("symbols_font.data"),
        1648u32,
    ),
    glyph_mapping: &::embedded_graphics::mono_font::mapping::StrGlyphMapping::new(
        "\u{ea6c}\u{ea87}\u{eab5}\u{eab6}\u{f1eb}\u{f02fd}\u{f12a1}",
        0usize,
    ),
    character_size: ::embedded_graphics::geometry::Size::new(103u32, 71u32),
    character_spacing: 0u32,
    baseline: 31u32,
    underline: ::embedded_graphics::mono_font::DecorationDimensions::new(33u32, 1u32),
    strikethrough: ::embedded_graphics::mono_font::DecorationDimensions::new(20u32, 1u32),
};
