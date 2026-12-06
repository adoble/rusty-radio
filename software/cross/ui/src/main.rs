#![no_std]
#![no_main]
#![deny(
    clippy::mem_forget,
    reason = "mem::forget is generally not safe to do with esp_hal types, especially those \
    holding buffers for the duration of a data transfer."
)]
// TODO see if we can reinstate this
//#![deny(clippy::large_stack_frames)]

mod hardware;
use esp_hal::Async;

use hardware::Hardware;

mod front_panel;
use front_panel::FrontPanel;

mod sendable_multiplexer_driver;
use sendable_multiplexer_driver::SendableMultiplexerDriver;

mod task;
use task::sync::TUNER_EVENTS_CHANNEL;
use task::{
    display::display, radio_control::load_station_config, radio_control::radio_control,
    tuner::tuner,
};

pub use radio_control_protocol::StationConfig;

use mcp23s17_async::Mcp23s17;

// Drivers
static FRONT_PANEL: StaticCell<FrontPanel> = StaticCell::new();

type SharedSpiBus = Mutex<CriticalSectionRawMutex, Spi<'static, esp_hal::Async>>;

pub type MultiplexerDriverType<'a> =
    Mcp23s17<SpiDeviceWithConfig<'a, CriticalSectionRawMutex, Spi<'a, esp_hal::Async>, Output<'a>>>;

use embassy_executor::Spawner;

use esp_hal::{
    clock::CpuClock,
    gpio::Output,
    spi::master::{Config as SpiConfig, Spi},
    time::Rate,
    uart::Uart,
};

use embassy_embedded_hal::shared_bus::asynch::spi::SpiDeviceWithConfig;
use embassy_sync::{blocking_mutex::raw::CriticalSectionRawMutex, mutex::Mutex};
use static_cell::StaticCell;

// use crate::task::sync::{TunerEventsChannelPublisher, TunerEventsChannelSubscriber};

#[allow(unused_imports)]
// use log::{debug, error, info, warn};
use defmt::{debug, error, info};

// The address of the mcp23s17 device. This is hardwired on the front panel.
pub const MULTIPLEXER_DEVICE_ADDR: u8 = 0x00;

// We need to share the front panel driver between tasks so put it in a static mutex.
pub static MULTIPLEXER_DRIVER: Mutex<CriticalSectionRawMutex, Option<SendableMultiplexerDriver>> =
    Mutex::new(None);

// #[panic_handler]
// fn panic(_: &core::panic::PanicInfo) -> ! {
//     loop {}
// }
use panic_rtt_target as _;

// This creates a default app-descriptor required by the esp-idf bootloader.
// For more information see: <https://docs.espressif.com/projects/esp-idf/en/stable/esp32/api-reference/system/app_image_format.html#application-description>
esp_bootloader_esp_idf::esp_app_desc!();

#[allow(
    clippy::large_stack_frames,
    reason = "it's not unusual to allocate larger buffers etc. in main"
)]
#[esp_rtos::main]
async fn main(spawner: Spawner) {
    // Set up the logger
    // esp_println::logger::init_logger(log::LevelFilter::Debug);
    // TODO set the logger level from the environment variables
    // esp_println::logger::init_logger_from_env();
    rtt_target::rtt_init_defmt!();

    let config = esp_hal::Config::default().with_cpu_clock(CpuClock::max());
    let peripherals = esp_hal::init(config);

    // Initialise gpio and spi peripherals. The initialised peripherals are then fields in the hardware struct
    // and are given symbolic names.
    let mut hardware = Hardware::init(peripherals);

    esp_rtos::start(hardware.system_timer.alarm0, hardware.software_interrupt0);

    info!("Starting UI");

    // Wrap the spi_bus in a Mutex and store statically
    static SPI_BUS: StaticCell<SharedSpiBus> = StaticCell::new();
    let spi_bus = SPI_BUS.init(Mutex::new(hardware.spi_bus_ui));

    // Setup spi for the front panel controller
    // Although the mutiplexer SPI speed can go up to 10MHz, using a lower frequency works just fine
    // (and gives less problems with transmission lines effects on the breadboard).
    let spi_multiplexer_config = SpiConfig::default().with_frequency(Rate::from_mhz(1));

    let spi_multiplexer_device: SpiDeviceWithConfig<
        '_,
        CriticalSectionRawMutex,
        Spi<'_, esp_hal::Async>,
        Output<'_>,
    > = SpiDeviceWithConfig::new(spi_bus, hardware.mux_cs, spi_multiplexer_config);

    // Set up the mutiplexer driver and provide a mutex for it. Using the sendable version.
    let multiplexer_driver: SendableMultiplexerDriver = SendableMultiplexerDriver(
        Mcp23s17::new(spi_multiplexer_device, MULTIPLEXER_DEVICE_ADDR)
            .await
            .unwrap(),
    );
    {
        *(MULTIPLEXER_DRIVER.lock().await) = Some(multiplexer_driver);
    }

    // Initalise the front panel containing the controls and make it static.
    let front_panel = FrontPanel::new()
        .await
        .expect("ERROR: Cannot initialise front panel");

    let front_panel = FRONT_PANEL.init(front_panel);

    // The uart is passed to a task so make it static
    let uart = {
        static UART: StaticCell<Uart<'_, Async>> = StaticCell::new();
        UART.init(hardware.uart0)
    };

    // Set up the end points of the tuner events channel. Setting the publishers and subscriber up this way to avoid borrow
    // problems when using the same publisher and subscriber for the (later spawned) tasks.
    // SAFETY: These calls fail only if the number of subscribers and publishers have been incorrectly set up
    // in TUNER_EVENTS_CHANNEL.This is then a programming error and should result in a panic, using unwrap here.
    let tuner_events_pub = TUNER_EVENTS_CHANNEL.publisher().unwrap();

    let radio_control_events_pub = TUNER_EVENTS_CHANNEL.publisher().unwrap();
    let radio_control_events_sub = TUNER_EVENTS_CHANNEL.subscriber().unwrap();

    let display_events_sub = TUNER_EVENTS_CHANNEL.subscriber().unwrap();

    // Wait until the radio is ready before getting the configuration.
    // If the radio laters goes into an unready state (e.g it has been restarted)
    // then the old loaded configuration will be used and any new configuration will
    // not be loaded.
    hardware.radio_ready.wait_for_low().await;

    info!("Radio ready");

    // Get the stations configuration from the radio processor and make it static.
    debug!("Before loading station config");

    let station_config = load_station_config(uart).await.unwrap();

    debug!("Loaded station config");

    static STATION_CONFIG: StaticCell<StationConfig> = StaticCell::new();
    let station_config = STATION_CONFIG.init(station_config);

    // Spawn the tuner task to read in the front panel controls and
    // convert this information to station ids.
    spawner.spawn(
        tuner(front_panel, station_config, tuner_events_pub).expect("FATAL: Could not spawn tuner"),
    );

    spawner.spawn(
        radio_control(uart, radio_control_events_sub, radio_control_events_pub)
            .expect("FATAL: Could not spawn radio_control"),
    );

    spawner.spawn(display(display_events_sub).expect("FATAL: Could not spawn display task"));
}
