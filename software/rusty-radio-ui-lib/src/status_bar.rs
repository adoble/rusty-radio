use embedded_graphics::{
    draw_target::DrawTarget,
    geometry::{Point, Size},
    pixelcolor::Rgb565,
    prelude::{Dimensions, Drawable, Primitive},
    primitives::{Line, PrimitiveStyle, Rectangle},
};

use crate::color_profile::ColorProfile;

pub struct StatusBar<'a> {
    position: Point,
    size: Size,
    colors: &'a ColorProfile,
    substrate_color: Rgb565,
}

impl<'a> StatusBar<'a> {
    pub fn new(
        position: Point,
        size: Size,
        colors: &'a ColorProfile,
        substrate_color: Rgb565,
    ) -> Self {
        //let wifi_status = WifiStatus::new(Point::new(725, position.y + 5), colors, substrate_color);
        Self {
            position,
            size,
            colors,
            substrate_color,
        }
    }
}

impl<'a> Drawable for StatusBar<'a> {
    type Color = Rgb565;
    type Output = ();

    fn draw<D>(&self, target: &mut D) -> Result<Self::Output, D::Error>
    where
        D: DrawTarget<Color = Self::Color>,
    {
        // Draw main rectangle background
        Rectangle::new(self.position, self.size)
            .into_styled(PrimitiveStyle::with_fill(self.substrate_color))
            .draw(target)?;

        // Draw bottom border line
        Line::new(
            Point::new(self.position.x, self.position.y + self.size.height as i32),
            Point::new(
                self.position.x + self.size.width as i32,
                self.position.y + self.size.height as i32,
            ),
        )
        .into_styled(PrimitiveStyle::with_stroke(self.colors.foreground(), 1))
        .draw(target)?;

        Ok(())
    }
}

impl<'a> Dimensions for StatusBar<'a> {
    fn bounding_box(&self) -> Rectangle {
        Rectangle::new(self.position, self.size)
    }
}
