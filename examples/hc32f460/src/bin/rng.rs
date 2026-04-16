#![no_std]
#![no_main]

use defmt::info;
use embassy_hdsc::rng::Rng;
use embassy_hdsc::Config;
use {defmt_rtt as _, panic_probe as _};

#[cortex_m_rt::entry]
fn main() -> ! {
    let p = embassy_hdsc::init(Config::default());
    let rng = Rng::new(p.RNG);

    loop {
        let val = rng.random_u32();
        info!("Random: 0x{:08x}", val);
        cortex_m::asm::delay(16_000_000);
    }
}
