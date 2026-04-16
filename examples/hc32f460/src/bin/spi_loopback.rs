#![no_std]
#![no_main]

use embassy_hdsc::spi::{Config as SpiConfig, Spi};
use embassy_hdsc::Config;
use embedded_hal::spi::SpiBus;
use {defmt_rtt as _, panic_probe as _};

#[cortex_m_rt::entry]
fn main() -> ! {
    let p = embassy_hdsc::init(Config::default());

    let mut spi = Spi::new(
        p.SPI1, p.PA6, p.PA7, p.PA3, 6, 6, 6, SpiConfig::default(),
    );

    let mut buf = [0x55u8; 4];
    loop {
        let _ = spi.transfer_in_place(&mut buf);
        cortex_m::asm::delay(8_000_000);
    }
}
