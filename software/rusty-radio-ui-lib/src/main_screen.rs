use embedded_graphics::Drawable;
use embedded_graphics::draw_target::DrawTarget;
use embedded_graphics::geometry::{AnchorPoint, Dimensions, Point, Size};
use embedded_graphics::mono_font::MonoTextStyle;
use embedded_graphics::pixelcolor::Rgb565;
use embedded_graphics::prelude::Primitive;
use embedded_graphics::primitives::{PrimitiveStyle, PrimitiveStyleBuilder, Rectangle, Styled};
use embedded_graphics::text::{Alignment, Text};

use crate::TuningScale;
use crate::color_profile::ColorProfile;
use crate::fonts::LARGE_FONT_40;

use crate::presets::Presets;
use crate::status_bar::StatusBar;
use crate::wifi_status::WifiStatus;
use stations::Stations;

// Design Note. All components are typically treated at the same level to make to code simpler.
// No attempt is made to have a deep hierachical structure as not trying to create a windowing
// system
pub struct MainScreen<'a, const NAME_LEN: usize, const URL_LEN: usize, const NUM_PRESETS: usize> {
    colors: &'a ColorProfile,
    stations: &'a Stations<NAME_LEN, URL_LEN, NUM_PRESETS>,
    tuning_area: Styled<Rectangle, PrimitiveStyle<Rgb565>>,
    tuning_scale: TuningScale<'a>,
    status_bar: StatusBar<'a>,
    wifi_status: WifiStatus<'a>,
    presets: Presets<'a, NAME_LEN, URL_LEN, NUM_PRESETS>,
}

impl<'a, const NAME_LEN: usize, const URL_LEN: usize, const NUM_PRESETS: usize>
    MainScreen<'a, NAME_LEN, URL_LEN, NUM_PRESETS>
{
    pub fn new(
        stations: &'a Stations<NAME_LEN, URL_LEN, NUM_PRESETS>,
        colors: &'a ColorProfile,
    ) -> MainScreen<'a, NAME_LEN, URL_LEN, NUM_PRESETS> {
        let substrate_color = colors.background();

        let wifi_status = WifiStatus::new(Point::new(750, 35), colors, substrate_color);

        // Create status bar at the top of the screen
        let status_bar = StatusBar::new(
            Point::new(0, 0),
            Size::new(800, 40), // Adjust width/height as needed
            colors,
            colors.background(),
        );

        let tuning_scale = TuningScale::new(
            Point::new(50, 300),
            Size::new(700, 70),
            // stations.number_stations() as u32,
            &colors,
            substrate_color,
        );

        let tuning_area_style = PrimitiveStyleBuilder::new()
            // .stroke_color(Rgb565::RED)
            .stroke_width(0)
            .fill_color(colors.background())
            .build();
        let tuning_area =
            // Rectangle::new(Point::new(45, 325), Size::new(750, 130)).into_styled(tuning_area_style);
            Rectangle::new(tuning_scale.bounding_box().top_left   , tuning_scale.bounding_box().size)
        .resized(tuning_scale.bounding_box().size + Size::new(10, 10), AnchorPoint::Center).into_styled(tuning_area_style);

        // Presets are always at the bottom of the screen
        let preset_size = 50;
        let presets = Presets::new(preset_size, &colors, colors.background(), stations);

        MainScreen::<NAME_LEN, URL_LEN, NUM_PRESETS> {
            colors,
            tuning_scale,
            tuning_area,
            status_bar,
            wifi_status,
            presets,
            //station_details,
            stations,
        }
    }

    ///  Returns Ok(true) of was able to move the cursor, i.e. was not clamped as at end of range.
    pub fn tune_delta<D>(&mut self, target: &mut D, delta: i32) -> Result<bool, D::Error>
    where
        D: DrawTarget<Color = embedded_graphics::pixelcolor::Rgb565>,
    {
        let moved = self.tuning_scale.move_cursor(target, delta)?;
        Ok(moved)
    }

    pub fn wifi_connected<D>(&mut self, target: &mut D, connected: bool) -> Result<(), D::Error>
    where
        D: DrawTarget<Color = embedded_graphics::pixelcolor::Rgb565>,
    {
        self.wifi_status.visible(connected);
        self.wifi_status.draw(target)?;
        Ok(())
    }
}

impl<'a, const NAME_LEN: usize, const URL_LEN: usize, const NUM_PRESETS: usize> Drawable
    for MainScreen<'a, NAME_LEN, URL_LEN, NUM_PRESETS>
{
    type Color = Rgb565;
    type Output = ();

    fn draw<D>(&self, target: &mut D) -> Result<Self::Output, D::Error>
    where
        D: DrawTarget<Color = Self::Color>,
    {
        self.status_bar.draw(target)?; // Draw status bar first
        self.tuning_area.draw(target)?;
        self.tuning_scale.draw(target)?;
        self.wifi_status.draw(target)?;

        // TODO init only once

        let text_style = MonoTextStyle::new(&LARGE_FONT_40, self.colors.primary_accent());

        if let Some(station) = self.stations.get_station(1) {
            let station_name = station.name();
            //let text_style = MonoTextStyle::new(&FONT_10X20, self.colors.primary_accent());
            //let text_style = MonoTextStyle::new(&PROFONT_24_POINT, self.colors.primary_accent());

            Text::with_alignment(
                &station_name,
                Point::new(400, 200), // Center of the screen
                text_style,
                Alignment::Center,
            )
            .draw(target)?;
        };

        self.presets.draw(target)?;

        Ok(())
    }
}
