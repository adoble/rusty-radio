use embedded_graphics::{
    pixelcolor::{Rgb565, Rgb888},
    prelude::{RgbColor, WebColors},
};

#[derive(Clone, Debug)]
pub struct ColorProfile {
    background: Rgb565,
    background_secondary: Rgb565,
    primary_accent: Rgb565,
    secondary_accent: Rgb565,
    text: Rgb565,
    foreground: Rgb565,
}

impl ColorProfile {
    pub fn new() -> ColorProfile {
        ColorProfile::default()
    }

    pub fn background(&self) -> Rgb565 {
        self.background
    }

    pub fn background_secondary(&self) -> Rgb565 {
        self.background_secondary
    }

    pub fn primary_accent(&self) -> Rgb565 {
        self.primary_accent
    }

    pub fn set_primary_accent(&mut self, color: Rgb565) {
        self.primary_accent = color;
    }

    pub fn secondary_accent(&self) -> Rgb565 {
        self.secondary_accent
    }

    pub fn set_secondary_accent(&mut self, color: Rgb565) {
        self.secondary_accent = color;
    }

    pub fn text(&self) -> Rgb565 {
        self.text
    }

    pub fn foreground(&self) -> Rgb565 {
        self.foreground
    }

    pub fn set_background(&mut self, color: Rgb565) {
        self.background = color;
    }

    pub fn set_background_secondary(&mut self, color: Rgb565) {
        self.background_secondary = color;
    }

    pub fn set_text(&mut self, color: Rgb565) {
        self.text = color;
    }

    pub fn set_foreground(&mut self, color: Rgb565) {
        self.foreground = color;
    }
}

impl Default for ColorProfile {
    fn default() -> Self {
        //let rgb_background_secondary = Rgb888::new(0x2C, 0x2C, 0x2C);

        Self {
            background: Rgb565::BLACK,
            // background_secondary: Rgb565::new(0x2c, 0x2c, 0x2c), // Rgb565::CSS_DARK_SLATE_GRAY,
            // background_secondary: Rgb565::new(0x04, 0x04, 0x04), //Dark Gray
            // background_secondary: Rgb565::from(rgb_background_secondary),
            background_secondary: Rgb565::from(Rgb888::new(0x1A, 0x1A, 0x1A)),
            text: Rgb565::WHITE,
            foreground: Rgb565::WHITE,
            primary_accent: Rgb565::CSS_MEDIUM_SEA_GREEN,
            secondary_accent: Rgb565::WHITE,
        }
    }
}
