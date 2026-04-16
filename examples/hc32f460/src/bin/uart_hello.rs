#![no_std]
#![no_main]

use embassy_hdsc::usart::{Config as UartConfig, Uart};
use embassy_hdsc::Config;
use embedded_io::Write;
use {defmt_rtt as _, panic_probe as _};

#[cortex_m_rt::entry]
fn main() -> ! {
    let p = embassy_hdsc::init(Config::default());

    let mut uart = Uart::new(
        p.USART1,
        p.PA9,
        p.PA10,
        5,
        5,
        UartConfig::default(),
    );

    loop {
        let _ = uart.write(b"Hello from embassy-hdsc!\r\n");
        cortex_m::asm::delay(16_000_000);
    }
}
