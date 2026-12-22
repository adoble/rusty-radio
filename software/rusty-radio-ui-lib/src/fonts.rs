// Generated from eg-font-converter
// pub const SYMBOLS_FONT: ::embedded_graphics::mono_font::MonoFont =
//     ::embedded_graphics::mono_font::MonoFont {
//         image: ::embedded_graphics::image::ImageRaw::new(
//             include_bytes!("../resources/symbols_font.raw"),
//             496u32,
//         ),
//         glyph_mapping: &::embedded_graphics::mono_font::mapping::StrGlyphMapping::new(
//             "\u{e86c}\u{ea87}\u{eab5}\u{eab6}\u{f1eb}\u{f02fd}\u{f12a1}",
//             0usize,
//         ),
//         character_size: ::embedded_graphics::geometry::Size::new(31u32, 21u32),
//         character_spacing: 0u32,
//         baseline: 9u32,
//         underline: ::embedded_graphics::mono_font::DecorationDimensions::new(11u32, 1u32),
//         strikethrough: ::embedded_graphics::mono_font::DecorationDimensions::new(6u32, 1u32),
//     };

// All mono-font sgenerated from eg-font-converter
pub const LARGE_FONT_40: ::embedded_graphics::mono_font::MonoFont =
    ::embedded_graphics::mono_font::MonoFont {
        image: ::embedded_graphics::image::ImageRaw::new(
            include_bytes!("../resources/RobotoMono-Medium-40.raw"),
            368u32,
        ),
        glyph_mapping: &::embedded_graphics::mono_font::mapping::StrGlyphMapping::new(
            " !#$&*-\x000:\0AZ\0azÄËÖßäëö",
            0usize,
        ),
        character_size: ::embedded_graphics::geometry::Size::new(23u32, 45u32),
        character_spacing: 0u32,
        baseline: 31u32,
        underline: ::embedded_graphics::mono_font::DecorationDimensions::new(33u32, 1u32),
        strikethrough: ::embedded_graphics::mono_font::DecorationDimensions::new(20u32, 1u32),
    };

pub const SYMBOLS_FONT: ::embedded_graphics::mono_font::MonoFont =
    ::embedded_graphics::mono_font::MonoFont {
        image: ::embedded_graphics::image::ImageRaw::new(
            include_bytes!("../resources/symbols_font.data"),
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
