#![no_std]
#![no_main]

use defmt::info;
use embassy_hdsc::i2c::{Config as I2cConfig, I2c};
use embassy_hdsc::Config;
use embedded_hal::i2c::I2c as I2cTrait;
use {defmt_rtt as _, panic_probe as _};

#[cortex_m_rt::entry]
fn main() -> ! {
    let p = embassy_hdsc::init(Config::default());

    let mut i2c = I2c::new(p.I2C1, p.PB6, p.PB5, 7, 7, I2cConfig::default());

    info!("Scanning I2C bus...");
    for addr in 0x08u8..=0x77 {
        let mut buf = [0u8; 1];
        if i2c.read(addr, &mut buf).is_ok() {
            info!("Found device at 0x{:02x}", addr);
        }
    }
    info!("Scan complete.");

    loop {
        cortex_m::asm::wfi();
    }
}
