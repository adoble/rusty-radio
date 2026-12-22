/// Display a scale with tick marks and a cursor that can be moved.
///
///
use embedded_graphics::draw_target::DrawTarget;

use embedded_graphics::geometry::{Dimensions, Point, Size};

// use embedded_graphics::mono_font::MonoTextStyle;
use embedded_graphics::prelude::Primitive;
use embedded_graphics::primitives::{
    Line, PrimitiveStyle, PrimitiveStyleBuilder, Rectangle, StrokeAlignment,
};

use embedded_graphics::Drawable;

use embedded_graphics::pixelcolor::Rgb565;

use crate::color_profile::ColorProfile;

const SCALE_HEIGHT: u32 = 10;
const PERIOD: u32 = 40;
const BLIP_LENGTH: i32 = 28;
const CURSOR_WIDTH: u32 = 2;

pub struct TuningScale<'a> {
    position: Point,
    size: Size,
    //number_stations: u32,
    /// Current x coordinate of the cursor
    cursor_x_position: i32,
    //cursor_width: u32,
    colors: &'a ColorProfile,
    substrate_color: Rgb565,
}

impl<'a> TuningScale<'a> {
    pub fn new(
        position: Point,
        size: Size,
        //number_stations: u32,
        colors: &'a ColorProfile,
        substrate_color: Rgb565,
    ) -> TuningScale<'a> {
        // Place the cursor in the middle
        let cursor_x_position = position.x + (size.width as i32 / 2);

        TuningScale {
            position,
            size,
            //number_stations,
            cursor_x_position,
            //cursor_width: 2,
            colors,
            substrate_color,
        }
    }
}

impl<'a> TuningScale<'a> {
    /// Returns Ok(true)  if it was adble to move the cursor, i.e it was not clamped.
    pub fn move_cursor<D>(&mut self, target: &mut D, delta: i32) -> Result<bool, D::Error>
    where
        D: DrawTarget<Color = embedded_graphics::pixelcolor::Rgb565>,
    {
        self.erase_cursor(target)?;
        let moved = self.move_cursor_position(delta);
        //self.draw(target)?;
        self.draw_cursor(target, self.colors.primary_accent())?;
        Ok(moved)
    }

    /// Returns true if it was adble to move the cursor, i.e it was not clamped.

    pub fn move_cursor_position(&mut self, delta: i32) -> bool {
        // Change the position by a delta
        self.cursor_x_position += delta;

        // Clamp
        let clamped = if self.cursor_x_position > self.position.x + self.size.width as i32 {
            self.cursor_x_position = self.position.x + self.size.width as i32;
            true
        } else if self.cursor_x_position < self.position.x {
            self.cursor_x_position = self.position.x;
            true
        } else {
            false
        };

        !clamped
    }

    pub fn cursor_position(&self) -> i32 {
        self.cursor_x_position
    }

    pub fn draw_cursor<D>(&self, target: &mut D, color: Rgb565) -> Result<(), D::Error>
    where
        D: DrawTarget<Color = embedded_graphics::pixelcolor::Rgb565>,
    {
        Line::new(
            Point::new(self.cursor_x_position, self.position.y + 1),
            Point::new(
                self.cursor_x_position,
                self.position.y + self.size.height as i32 - 2,
            ),
        )
        .into_styled(PrimitiveStyle::with_stroke(
            // self.colors.primary_accent(),
            color,
            CURSOR_WIDTH,
        ))
        .draw(target)?;

        Ok(())
    }

    pub fn erase_cursor<D>(&self, target: &mut D) -> Result<(), D::Error>
    where
        D: DrawTarget<Color = embedded_graphics::pixelcolor::Rgb565>,
    {
        // Erase the cursor

        self.draw_cursor(target, self.substrate_color)?;

        // Redo the scale where the cursor was removed.
        let v_mid = self.midpoint();

        if (self.cursor_x_position - self.position.x) % PERIOD as i32 <= BLIP_LENGTH {
            // Inside the blip so redraw with the blip color
            Line::new(
                Point::new(self.cursor_x_position, v_mid.y - (SCALE_HEIGHT / 2) as i32),
                Point::new(
                    self.cursor_x_position,
                    v_mid.y + (SCALE_HEIGHT / 2) as i32 - 1,
                ),
            )
            .into_styled(PrimitiveStyle::with_stroke(
                self.colors.primary_accent(),
                CURSOR_WIDTH,
            ))
            .draw(target)?;
        }

        Ok(())
    }

    fn midpoint(&self) -> Point {
        Point {
            x: self.position.x + (self.size.width as i32 / 2),

            y: self.position.y + (self.size.height as i32 / 2),
        }
    }
}

impl<'a> Drawable for TuningScale<'a> {
    type Color = Rgb565;
    type Output = ();

    /// Draws the cursor with the primary accent color
    /// Draws the blip with the primary accent color

    fn draw<D>(&self, target: &mut D) -> Result<Self::Output, D::Error>
    where
        D: DrawTarget<Color = Self::Color>,
    {
        // Draw box
        // let box_style = PrimitiveStyleBuilder::new()
        //     .stroke_color(Rgb565::CSS_DIM_GRAY)
        //     .stroke_width(1)
        //     .build();
        // Rectangle::new(self.position, self.size)
        //     .into_styled(box_style)
        //     .draw(target)?;

        let scale_style = PrimitiveStyleBuilder::new()
            .stroke_color(self.colors.primary_accent())
            .stroke_width(SCALE_HEIGHT)
            .stroke_alignment(StrokeAlignment::Center)
            .build();

        //let v_mid = self.position.y + (self.size.height as i32 / 2);
        let midpoint = self.midpoint();
        // let v_mid = self.position.y + (self.size.height as i32 / 2);
        let v_mid = midpoint.y;

        for x in
            (self.position.x..(self.position.x + self.size.width as i32)).step_by(PERIOD as usize)
        {
            let mut end_point = x + BLIP_LENGTH;
            if end_point >= self.position.x + self.size.width as i32 {
                // Last blip over-steps scale frame
                end_point = self.position.x + self.size.width as i32 - 1;
            }

            Line::new(Point::new(x, v_mid), Point::new(end_point, v_mid))
                // .into_styled(PrimitiveStyle::with_stroke(self.colors.foreground(), 1))
                .into_styled(scale_style)
                .draw(target)?;
        }

        // Now the cursor
        // Line::new(
        //     Point::new(self.cursor_x_position, self.position.y),
        //     Point::new(
        //         self.cursor_x_position,
        //         self.position.y + self.size.height as i32,
        //     ),
        // )
        // .into_styled(PrimitiveStyle::with_stroke(
        //     self.colors.primary_accent(),
        //     CURSOR_WIDTH,
        // ))
        // .draw(target)?;

        self.draw_cursor(target, self.colors.primary_accent())?;

        Ok(())
    }
}

impl<'a> Dimensions for TuningScale<'a> {
    fn bounding_box(&self) -> Rectangle {
        Rectangle {
            top_left: self.position,
            size: self.size,
        }
    }
}
