use embedded_graphics::{
    Drawable,
    draw_target::DrawTarget,
    geometry::{Dimensions, Point, Size},
    pixelcolor::Rgb565,
    prelude::*,
    primitives::{Line, PrimitiveStyle, Rectangle},
};

use heapless::String;

use crate::color_profile::ColorProfile;
use crate::preset::Preset;

use stations::Stations;

const PADDING_TOP: u32 = 10;
const PADDING_BOTTOM: u32 = 3;
const PADDING_HORIZONTAL: u32 = 10;
const PRESET_BOX_WIDTH: u32 = 150;

/// Simple presets widget: draws a row of boxes representing presets.
pub struct Presets<'a, const NAME_LEN: usize, const URL_LEN: usize, const NUM_PRESETS: usize> {
    position: Point,
    size: Size,
    colors: &'a ColorProfile,
    // TODO substrate_color
    #[allow(unused)]
    substrate_color: Rgb565,
    stations: &'a Stations<NAME_LEN, URL_LEN, NUM_PRESETS>,
}

impl<'a, const NAME_LEN: usize, const URL_LEN: usize, const NUM_PRESETS: usize>
    Presets<'a, NAME_LEN, URL_LEN, NUM_PRESETS>
{
    // Presets are always at the bottom of the screen
    pub fn new(
        height: u32,
        colors: &'a ColorProfile,
        substrate_color: Rgb565,
        stations: &'a Stations<NAME_LEN, URL_LEN, NUM_PRESETS>,
    ) -> Self {
        // TODO change all screen width 800s and screen height 480s to a constant

        let position = Point::new(0, 480 - height as i32);
        let size = Size::new(800, height);

        Self {
            position,
            size,
            colors,
            substrate_color,
            stations,
        }
    }
}

impl<'a, const NAME_LEN: usize, const URL_LEN: usize, const NUM_PRESETS: usize> Drawable
    for Presets<'a, NAME_LEN, URL_LEN, NUM_PRESETS>
{
    type Color = Rgb565;
    type Output = ();

    fn draw<D>(&self, target: &mut D) -> Result<Self::Output, D::Error>
    where
        D: DrawTarget<Color = Self::Color>,
    {
        // Draw a line at the top of the presets area
        Line::new(self.position, Point::new(800, self.position.y))
            .into_styled(PrimitiveStyle::with_stroke(
                self.colors.secondary_accent(),
                1,
            ))
            .draw(target)?;

        let mut box_pos = self.position;
        box_pos.x = 2 * PADDING_HORIZONTAL as i32;
        let box_size = Size::new(
            PRESET_BOX_WIDTH,
            self.size.height - PADDING_TOP - PADDING_BOTTOM,
        );

        // There are only 4 presets in Rusty Radio
        let max_number_presets = NUM_PRESETS as u32;
        let pitch = (800 - (max_number_presets * box_size.width)) / (max_number_presets + 1);
        let preset_y_pos = self.position.y;

        for i in 0..NUM_PRESETS as i32 {
            let preset_pos = Point::new(
                (i + 1) * pitch as i32 + i * PRESET_BOX_WIDTH as i32,
                preset_y_pos + PADDING_TOP as i32,
            );

            // TODO This code is very un-idomatic, but seemed to be the only way to get rid of borrow errors.
            // Rewrite it.
            let preset_station = self.stations.preset(i as usize);
            let mut preset_station_name = String::<NAME_LEN>::new();

            if preset_station.is_some() {
                let (_id, station) = preset_station.unwrap();
                preset_station_name.push_str(&station.name()).unwrap();
            }

            Preset::<NAME_LEN>::new(preset_pos, box_size, self.colors)
                .with_name(preset_station_name.as_str())
                .draw(target)?;
        }

        Ok(())
    }
}

impl<'a, const NAME_LEN: usize, const URL_LEN: usize, const NUM_PRESETS: usize> Dimensions
    for Presets<'a, NAME_LEN, URL_LEN, NUM_PRESETS>
{
    fn bounding_box(&self) -> Rectangle {
        Rectangle::new(self.position, self.size)
    }
}
