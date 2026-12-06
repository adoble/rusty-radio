/// Montitor the RADIO-READY signal from the radio processor and
/// if low (i.e. the radio is ready) then  drive the SYS-READY
/// signal low.
/// This will then eanble the commincation between the UI and Radio processors.
/// This is done to avoid the processor boot messages being sent between the
/// processors
use esp_hal::gpio::{Input, Output};

#[allow(unused_imports)]
use defmt::{debug, error, info, warn};

#[embassy_executor::task]
pub async fn ready(
    radio_ready: &'static mut Input<'static>,
    sys_ready: &'static mut Output<'static>,
) {
    loop {
        if radio_ready.is_low() {
            // Allow the processors to connect over the serial interface
            sys_ready.set_low();
        } else {
            sys_ready.set_high();
        }
    }
}
