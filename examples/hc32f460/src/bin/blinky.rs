#![no_std]
#![no_main]

use embassy_hdsc::gpio::{Level, Output, OutputType};
use embassy_hdsc::Config;
use {defmt_rtt as _, panic_probe as _};

#[cortex_m_rt::entry]
fn main() -> ! {
    let p = embassy_hdsc::init(Config::default());
    let mut led = Output::new(p.PE6, Level::Low, OutputType::PushPull);

    loop {
        led.set_high();
        cortex_m::asm::delay(8_000_000);
        led.set_low();
        cortex_m::asm::delay(8_000_000);
    }
}
