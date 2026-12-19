use esp_hal::gpio::Output;

use embassy_time::Timer;

/// Produces a pulse chain to show that the processor is still alive
#[embassy_executor::task]
pub async fn heartbeat(mut heartbeat_pin: Output<'static>) {
    loop {
        heartbeat_pin.set_high();
        Timer::after_millis(100).await;
        heartbeat_pin.set_low();
        Timer::after_millis(100).await;
    }
}
