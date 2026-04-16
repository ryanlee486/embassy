#![no_std]
#![no_main]

use defmt::info;
use embassy_hdsc::wdg::Wdt;
use embassy_hdsc::Config;
use {defmt_rtt as _, panic_probe as _};

#[cortex_m_rt::entry]
fn main() -> ! {
    let p = embassy_hdsc::init(Config::default());
    let wdt = Wdt::new(p.WDT);

    info!("Watchdog example - feeding every loop");
    loop {
        wdt.feed();
        cortex_m::asm::delay(8_000_000);
    }
}
