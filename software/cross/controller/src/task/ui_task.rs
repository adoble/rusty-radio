use embassy_executor::task;

use esp_hal::delay::Delay;

use embedded_graphics::{pixelcolor::Rgb565, prelude::*};

// use esp_println::println;
#[allow(unused_imports)]
use defmt::{debug, error, info};

use ra8875::RA8875;

use rusty_radio_ui_lib::{ColorProfile, MainScreen};

use stations::Stations;

use crate::SpiDisplayDeviceType;
use crate::{MAX_STATION_NAME_LEN, MAX_STATION_URL_LEN, NUMBER_PRESETS};

#[task]
pub async fn ui_task(
    spi_display_device: &'static mut SpiDisplayDeviceType, //display_driver: &'static mut DisplayDriverType,
    stations: &'static mut Stations<MAX_STATION_NAME_LEN, MAX_STATION_URL_LEN, NUMBER_PRESETS>,
) {
    let delay = Delay::new();

    let mut display_driver = RA8875::new(spi_display_device, delay, (800, 480));
    display_driver.init().unwrap();

    debug!(
        "Driver initialised.Screen dimensions are {:?}.",
        display_driver.size()
    );

    display_driver.display_on(true).unwrap();

    //display_driver.gpiox(true).unwrap();// Enable TFT - display enable tied to GPIOX

    display_driver
        .pwm1_config(true, 0x1A) // RA8875_PWM_CLK_DIV1024
        .unwrap();
    display_driver.pwm1_out(255).unwrap();

    debug!("Display On.");

    let mut color_profile = ColorProfile::new();
    color_profile.set_text(Rgb565::GREEN);
    color_profile.set_foreground(Rgb565::GREEN);
    color_profile.set_primary_accent(Rgb565::GREEN);

    // TODO Fill the screen with the color profile background color
    display_driver
        // .fill_screen(color_profile.background().into() )
        .fill_screen(0x000000)
        .unwrap();

    debug!("Screen filled.");

    let mut main_screen = MainScreen::new(stations, &color_profile);
    debug!("main_screen init.");

    main_screen.draw(&mut display_driver).unwrap();
    debug!("main_screen displayed.");

    let mut delta = 5;

    loop {
        // embassy_time::Timer::after(embassy_time::Duration::from_millis(33)).await;

        let moved = main_screen.tune_delta(&mut display_driver, delta).unwrap();

        if !moved {
            //Reverse the direction
            delta = -delta;
            info!("INFO: Reversing tuner direction - delta={}", delta);
        }
    }
}
