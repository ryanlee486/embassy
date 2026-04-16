#![no_std]
#![allow(async_fn_in_trait)]

#[cfg(not(hc32f460))]
compile_error!("No chip feature selected. Enable exactly one of: hc32f460");

#[macro_use]
mod fmt;

#[cfg(feature = "unstable-pac")]
pub use hc32f460_pac as pac;
#[cfg(not(feature = "unstable-pac"))]
pub(crate) use hc32f460_pac as pac;

pub mod chips;

#[cfg(hc32f460)]
pub use chips::hc32f460::{init, interrupt, Peripherals};

pub mod gpio;
pub mod intc;
pub mod rcc;

#[cfg(usart)]
pub mod usart;

#[cfg(dma)]
pub mod dma;

#[cfg(exti)]
pub mod exti;

#[cfg(i2s)]
pub mod i2s;

#[cfg(wdt)]
pub mod wdg;

#[cfg(trng)]
pub mod rng;

#[cfg(spi)]
pub mod spi;

#[cfg(i2c)]
pub mod i2c;

#[cfg(flash_peripheral)]
pub mod flash;

pub mod crc;

#[cfg(feature = "_time-driver")]
mod time_driver;

pub struct Config {
    pub rcc: rcc::Config,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            rcc: rcc::Config::default(),
        }
    }
}

#[macro_export]
macro_rules! bind_interrupts {
    ($(#[$attr:meta])* $vis:vis struct $name:ident {
        $(
            $(#[cfg($cond_irq:meta)])?
            $irq:ident => $(
                $(#[cfg($cond_handler:meta)])?
                $handler:ty
            ),*;
        )*
    }) => {
        $(#[$attr])*
        $vis struct $name;

        $(
            $(#[cfg($cond_irq)])?
            #[allow(non_snake_case)]
            #[no_mangle]
            unsafe extern "C" fn $irq() {
                $(
                    $(#[cfg($cond_handler)])?
                    <$handler as $crate::interrupt::typelevel::Handler<$crate::interrupt::typelevel::$irq>>::on_interrupt();
                )*
            }
        )*
    };
}
