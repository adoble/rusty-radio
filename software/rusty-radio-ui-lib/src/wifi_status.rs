use embedded_graphics::{mono_font::MonoTextStyle, pixelcolor::Rgb565, prelude::*, text::Text};

use crate::{color_profile::ColorProfile, fonts::SYMBOLS_FONT};

pub struct WifiStatus<'a> {
    position: Point,
    //image_data: &'a [u8],
    visible: bool,
    colors: &'a ColorProfile,
    substrate_color: Rgb565,
}

impl<'a> WifiStatus<'a> {
    pub fn new(position: Point, colors: &'a ColorProfile, substrate_color: Rgb565) -> Self {
        //let image_data = include_bytes!("../resources/wifi_icon.bmp");

        Self {
            position,
            //  image_data,
            visible: true,
            colors,
            substrate_color,
        }
    }

    pub fn visible(&mut self, status: bool) {
        self.visible = status;
    }
}

impl<'a> Drawable for WifiStatus<'a> {
    type Color = Rgb565;
    type Output = ();

    fn draw<D>(&self, target: &mut D) -> Result<Self::Output, D::Error>
    where
        D: DrawTarget<Color = Self::Color>,
    {
        // if self.visible {
        //     // SAFETY. This is an infallible operation
        //     let bmp = Bmp::<Rgb565>::from_slice(self.image_data).unwrap();

        //     // TODO color the icon

        //     let image = Image::new(&bmp, self.position);
        //     image.draw(target)?;
        // } else {
        //     Rectangle::new(self.position, Size::new(32, 32))
        //         .into_styled(PrimitiveStyle::with_fill(self.substrate_color))
        //         .draw(target)?;
        // }

        let symbol_style = if self.visible {
            MonoTextStyle::new(&SYMBOLS_FONT, self.colors.primary_accent())
        } else {
            MonoTextStyle::new(&SYMBOLS_FONT, self.substrate_color)
        };
        Text::new("\u{f1eb}", self.position, symbol_style).draw(target)?;
        Ok(())
    }
}
