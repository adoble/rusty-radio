use embedded_graphics::{
    Drawable,
    draw_target::DrawTarget,
    geometry::{Dimensions, Point, Size},
    mono_font::{MonoTextStyle, iso_8859_1::FONT_10X20},
    pixelcolor::Rgb565,
    prelude::*,
    primitives::{PrimitiveStyle, Rectangle},
    text::Text,
};

use crate::color_profile::ColorProfile;

use heapless::String;

const PADDING: u32 = 5;

/// A single preset box that displays a station name.
pub struct Preset<'a, const NAME_LEN: usize> {
    position: Point,
    size: Size,
    colors: &'a ColorProfile,
    name: Option<&'a str>,
    selected: bool,
}

impl<'a, const NAME_LEN: usize> Preset<'a, NAME_LEN> {
    pub fn new(position: Point, size: Size, colors: &'a ColorProfile) -> Self {
        Self {
            position,
            size,
            colors,
            name: None,
            selected: false,
        }
    }

    pub fn with_name(mut self, name: &'a str) -> Self {
        self.name = Some(name);
        self
    }

    #[allow(unused)]
    pub fn set_selected(&mut self, selected: bool) {
        self.selected = selected;
        todo!();
    }
}

impl<'a, const NAME_LEN: usize> Drawable for Preset<'a, NAME_LEN> {
    type Color = Rgb565;
    type Output = ();

    fn draw<D>(&self, target: &mut D) -> Result<Self::Output, D::Error>
    where
        D: DrawTarget<Color = Self::Color>,
    {
        // Draw background rectangle
        // TODO
        #[allow(dead_code, unused)]
        let bg_color = if self.selected {
            self.colors.primary_accent()
        } else {
            self.colors.background_secondary()
        };

        // Draw border
        Rectangle::new(self.position, self.size)
            .into_styled(PrimitiveStyle::with_stroke(self.colors.foreground(), 1))
            .draw(target)?;

        // Draw text
        let text_style = MonoTextStyle::new(&FONT_10X20, self.colors.primary_accent());

        // Draw the text in the center of the rectangle
        let text = self.name.map_or("", |name| name);
        let char_size = FONT_10X20.character_size;
        let char_w = char_size.width as i32;
        let char_h = char_size.height as i32;
        let text_len = text.len() as i32; // mono-font: bytes == glyphs for ASCII
        let mut text_w = char_w * text_len;

        // Abbreviate the station name
        let mut abbreviated_station_name = String::<NAME_LEN>::new();
        let preset_station_name = if text_w > (self.size.width - 2 * PADDING) as i32 {
            let new_text_width =
                ((self.size.width - 2 * PADDING as u32) / char_w.unsigned_abs()) as usize;

            // SAFETY: The abbreviated name is always shorter than NAME_LEN
            let _ = abbreviated_station_name.push_str(&text[0..new_text_width - 3]);
            let _ = abbreviated_station_name.push_str("...");

            &abbreviated_station_name
        } else {
            text
        };

        text_w = char_w * preset_station_name.len() as i32;

        let x = self.position.x + ((self.size.width as i32 - text_w) / 2);

        let y = self.position.y + char_h + PADDING as i32;

        Text::new(preset_station_name, Point::new(x, y), text_style).draw(target)?;

        Ok(())
    }
}

impl<'a, const NAME_LEN: usize> Dimensions for Preset<'a, NAME_LEN> {
    fn bounding_box(&self) -> Rectangle {
        Rectangle::new(self.position, self.size)
    }
}
