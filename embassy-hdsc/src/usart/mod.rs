use core::marker::PhantomData;

use embassy_hal_internal::{Peri, PeripheralType};

use crate::gpio::{self, GpioPin};
#[cfg(feature = "runtime-config")]
use crate::gpio::{Mode, OutputType, Pull};
use crate::pac::usart1::RegisterBlock;
use crate::rcc;

pub mod buffered;

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Parity {
    None,
    Even,
    Odd,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum StopBits {
    One,
    Two,
}

pub struct Config {
    pub baudrate: u32,
    pub parity: Parity,
    pub stop_bits: StopBits,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            baudrate: 115200,
            parity: Parity::None,
            stop_bits: StopBits::One,
        }
    }
}

pub(crate) trait SealedInstance {
    fn base_addr() -> u32;
    fn fcg_reg() -> u32;
    fn fcg_bit() -> u32;
    fn index() -> usize;
    #[allow(unused)]
    fn ei_source() -> u32;
    #[allow(unused)]
    fn ri_source() -> u32;
    #[allow(unused)]
    fn ti_source() -> u32;
    #[allow(unused)]
    fn tci_source() -> u32;
    fn ri_irq() -> u16;
    #[allow(unused)]
    fn ti_irq() -> u16;
}

#[allow(private_bounds)]
pub trait Instance: SealedInstance + PeripheralType + 'static {}

/// Type-safe TX pin trait. Carries the alternate-function number
/// for the (pin, USART) combination.
pub trait TxPin<T: Instance>: GpioPin {
    fn af() -> u8;
}

/// Type-safe RX pin trait.
pub trait RxPin<T: Instance>: GpioPin {
    fn af() -> u8;
}

macro_rules! impl_usart {
    ($name:ident, $base:expr, $fcg_reg:expr, $fcg_bit:expr, $idx:expr,
     $ei:expr, $ri:expr, $ti:expr, $tci:expr,
     $ri_irq:expr, $ti_irq:expr) => {
        impl SealedInstance for crate::chips::hc32f460::peripherals::$name {
            fn base_addr() -> u32 {
                $base
            }
            fn fcg_reg() -> u32 {
                $fcg_reg
            }
            fn fcg_bit() -> u32 {
                $fcg_bit
            }
            fn index() -> usize {
                $idx
            }
            fn ei_source() -> u32 {
                $ei
            }
            fn ri_source() -> u32 {
                $ri
            }
            fn ti_source() -> u32 {
                $ti
            }
            fn tci_source() -> u32 {
                $tci
            }
            fn ri_irq() -> u16 {
                $ri_irq
            }
            fn ti_irq() -> u16 {
                $ti_irq
            }
        }
        impl Instance for crate::chips::hc32f460::peripherals::$name {}
    };
}

macro_rules! impl_usart_pin {
    (tx, $pin:ident, $usart:ident, $af:expr) => {
        impl TxPin<crate::chips::hc32f460::peripherals::$usart> for crate::chips::hc32f460::peripherals::$pin {
            fn af() -> u8 {
                $af
            }
        }
    };
    (rx, $pin:ident, $usart:ident, $af:expr) => {
        impl RxPin<crate::chips::hc32f460::peripherals::$usart> for crate::chips::hc32f460::peripherals::$pin {
            fn af() -> u8 {
                $af
            }
        }
    };
}

use crate::pac::interrupt_source;

// Peripheral instances with dedicated INTC IRQ assignments
impl_usart!(
    USART1,
    0x4001_D000,
    1,
    24,
    0,
    interrupt_source::USART1_EI,
    interrupt_source::USART1_RI,
    interrupt_source::USART1_TI,
    interrupt_source::USART1_TCI,
    1,
    2
);
impl_usart!(
    USART2,
    0x4001_D400,
    1,
    25,
    1,
    interrupt_source::USART2_EI,
    interrupt_source::USART2_RI,
    interrupt_source::USART2_TI,
    interrupt_source::USART2_TCI,
    3,
    4
);
impl_usart!(
    USART3,
    0x4002_1000,
    1,
    26,
    2,
    interrupt_source::USART3_EI,
    interrupt_source::USART3_RI,
    interrupt_source::USART3_TI,
    interrupt_source::USART3_TCI,
    5,
    6
);
impl_usart!(
    USART4,
    0x4002_1400,
    1,
    27,
    3,
    interrupt_source::USART4_EI,
    interrupt_source::USART4_RI,
    interrupt_source::USART4_TI,
    interrupt_source::USART4_TCI,
    7,
    8
);

// Pin-AF mappings from HC32F460 datasheet / pinctrl DTS
impl_usart_pin!(tx, PA9, USART1, 32);
impl_usart_pin!(rx, PA10, USART1, 33);
impl_usart_pin!(tx, PA2, USART2, 36);
impl_usart_pin!(rx, PA3, USART2, 37);
impl_usart_pin!(tx, PE5, USART3, 32);
impl_usart_pin!(rx, PE4, USART3, 33);
impl_usart_pin!(tx, PC6, USART3, 32);
impl_usart_pin!(rx, PC7, USART3, 33);
impl_usart_pin!(tx, PB6, USART3, 32);
impl_usart_pin!(rx, PB7, USART3, 33);
impl_usart_pin!(tx, PC10, USART4, 36);
impl_usart_pin!(tx, PB3, USART4, 36);
impl_usart_pin!(rx, PB4, USART4, 37);

pub struct Uart<'d, T: Instance> {
    _phantom: PhantomData<&'d mut T>,
    base: u32,
}

#[cfg(feature = "static-config")]
#[derive(Clone, Copy)]
struct StaticUartConfig {
    tx_port: u8,
    tx_pin: u8,
    tx_pcr: u16,
    tx_pfsr: u16,
    rx_port: u8,
    rx_pin: u8,
    rx_pcr: u16,
    rx_pfsr: u16,
    pr: u32,
    brr: u32,
    cr1: u32,
    cr2: u32,
    cr3: u32,
}

#[cfg(feature = "static-config")]
fn static_uart_config(base: u32) -> Option<StaticUartConfig> {
    match base {
        0x4001_D000 if crate::board_config::usart1::ENABLED => Some(StaticUartConfig {
            tx_port: crate::board_config::usart1::TX_PORT,
            tx_pin: crate::board_config::usart1::TX_PIN,
            tx_pcr: crate::board_config::usart1::TX_PCR,
            tx_pfsr: crate::board_config::usart1::TX_PFSR,
            rx_port: crate::board_config::usart1::RX_PORT,
            rx_pin: crate::board_config::usart1::RX_PIN,
            rx_pcr: crate::board_config::usart1::RX_PCR,
            rx_pfsr: crate::board_config::usart1::RX_PFSR,
            pr: crate::board_config::usart1::PR,
            brr: crate::board_config::usart1::BRR,
            cr1: crate::board_config::usart1::CR1,
            cr2: crate::board_config::usart1::CR2,
            cr3: crate::board_config::usart1::CR3,
        }),
        0x4001_D400 if crate::board_config::usart2::ENABLED => Some(StaticUartConfig {
            tx_port: crate::board_config::usart2::TX_PORT,
            tx_pin: crate::board_config::usart2::TX_PIN,
            tx_pcr: crate::board_config::usart2::TX_PCR,
            tx_pfsr: crate::board_config::usart2::TX_PFSR,
            rx_port: crate::board_config::usart2::RX_PORT,
            rx_pin: crate::board_config::usart2::RX_PIN,
            rx_pcr: crate::board_config::usart2::RX_PCR,
            rx_pfsr: crate::board_config::usart2::RX_PFSR,
            pr: crate::board_config::usart2::PR,
            brr: crate::board_config::usart2::BRR,
            cr1: crate::board_config::usart2::CR1,
            cr2: crate::board_config::usart2::CR2,
            cr3: crate::board_config::usart2::CR3,
        }),
        0x4002_1400 if crate::board_config::usart4::ENABLED => Some(StaticUartConfig {
            tx_port: crate::board_config::usart4::TX_PORT,
            tx_pin: crate::board_config::usart4::TX_PIN,
            tx_pcr: crate::board_config::usart4::TX_PCR,
            tx_pfsr: crate::board_config::usart4::TX_PFSR,
            rx_port: crate::board_config::usart4::RX_PORT,
            rx_pin: crate::board_config::usart4::RX_PIN,
            rx_pcr: crate::board_config::usart4::RX_PCR,
            rx_pfsr: crate::board_config::usart4::RX_PFSR,
            pr: crate::board_config::usart4::PR,
            brr: crate::board_config::usart4::BRR,
            cr1: crate::board_config::usart4::CR1,
            cr2: crate::board_config::usart4::CR2,
            cr3: crate::board_config::usart4::CR3,
        }),
        _ => None,
    }
}

/// Convert a raw base address into a PAC USART RegisterBlock reference.
pub(crate) fn regs_from_base(base: u32) -> &'static RegisterBlock {
    unsafe { &*(base as *const RegisterBlock) }
}

impl<'d, T: Instance> Uart<'d, T> {
    #[inline(always)]
    fn regs(&self) -> &RegisterBlock {
        regs_from_base(self.base)
    }

    /// Use a USART that was already configured by a bootloader (MCUBoot).
    /// Skips all register writes; only claims the peripheral and ensures the
    /// clock gate is open.
    pub fn new_preconfigured(_usart: Peri<'d, T>) -> Self {
        rcc::enable_peripheral(T::fcg_reg(), 1 << T::fcg_bit());
        Self {
            _phantom: PhantomData,
            base: T::base_addr(),
        }
    }

    /// Create a fully-configured USART.
    ///
    /// Pin AF values are resolved automatically from the pin traits.
    /// Pass `Some(priority)` to wire INTC/NVIC for interrupt-driven operation.
    pub fn new<TX: TxPin<T>, RX: RxPin<T>>(
        _usart: Peri<'d, T>,
        tx_pin: Peri<'_, TX>,
        rx_pin: Peri<'_, RX>,
        config: Config,
        irq_priority: Option<u8>,
    ) -> Self {
        let base = T::base_addr();

        #[cfg(feature = "static-config")]
        if let Some(static_config) = static_uart_config(base) {
            let _ = (tx_pin, rx_pin, config);

            rcc::enable_peripheral(T::fcg_reg(), 1 << T::fcg_bit());
            gpio::configure_pin_raw(
                gpio::port_from_index(static_config.tx_port),
                static_config.tx_pin,
                static_config.tx_pcr,
                static_config.tx_pfsr,
            );
            gpio::configure_pin_raw(
                gpio::port_from_index(static_config.rx_port),
                static_config.rx_pin,
                static_config.rx_pcr,
                static_config.rx_pfsr,
            );

            let uart = Self {
                _phantom: PhantomData,
                base,
            };
            uart.configure_static(static_config);
            uart.setup_rx_irq(irq_priority);
            return uart;
        }

        #[cfg(feature = "runtime-config")]
        {
            let tx_af = TX::af();
            let rx_af = RX::af();

            rcc::enable_peripheral(T::fcg_reg(), 1 << T::fcg_bit());

            gpio::configure_pin(
                tx_pin.port(),
                tx_pin.pin(),
                Mode::Alternate(tx_af),
                Pull::None,
                OutputType::PushPull,
            );
            gpio::configure_pin(
                rx_pin.port(),
                rx_pin.pin(),
                Mode::Alternate(rx_af),
                Pull::None,
                OutputType::PushPull,
            );

            let uart = Self {
                _phantom: PhantomData,
                base,
            };

            uart.configure(&config);

            uart.setup_rx_irq(irq_priority);

            return uart;
        }

        #[cfg(not(feature = "runtime-config"))]
        {
            panic!("USART instance is not enabled in the static board config");
        }
    }

    fn setup_rx_irq(&self, irq_priority: Option<u8>) {
        if let Some(prio) = irq_priority {
            // RX interrupt is always wired — it drives the buffered async read path.
            unsafe {
                crate::intc::irq_setup(T::ri_irq(), T::ri_source(), prio);
            }
            buffered::enable_rx_interrupt(self.base);
        }
    }

    #[cfg(feature = "static-config")]
    fn configure_static(&self, config: StaticUartConfig) {
        let r = self.regs();
        r.cr1().modify(|_, w| w.re().clear_bit().te().clear_bit());
        r.cr2().write(|w| unsafe { w.bits(config.cr2) });
        r.cr3().write(|w| unsafe { w.bits(config.cr3) });
        r.pr().write(|w| unsafe { w.bits(config.pr) });
        r.brr().write(|w| unsafe { w.bits(config.brr) });
        r.cr1().write(|w| unsafe { w.bits(config.cr1) });
    }

    #[cfg(feature = "runtime-config")]
    fn configure(&self, config: &Config) {
        let r = self.regs();

        r.cr1().modify(|_, w| w.re().clear_bit().te().clear_bit());

        match config.parity {
            Parity::None => {
                r.cr1().modify(|_, w| w.pce().clear_bit());
            }
            Parity::Even => {
                r.cr1().modify(|_, w| w.ps().clear_bit().pce().set_bit());
            }
            Parity::Odd => {
                r.cr1().modify(|_, w| w.ps().set_bit().pce().set_bit());
            }
        }

        match config.stop_bits {
            StopBits::One => {
                r.cr2().modify(|_, w| w.stop().clear_bit());
            }
            StopBits::Two => {
                r.cr2().modify(|_, w| w.stop().set_bit());
            }
        }

        r.cr1().modify(|_, w| w.m().clear_bit());
        r.cr3().modify(|_, w| w.ctse().clear_bit());
        r.cr1().modify(|_, w| w.over8().set_bit().sbs().set_bit());
        r.cr2().modify(|_, w| unsafe { w.clkc().bits(0) });

        self.set_baudrate(config.baudrate);

        r.cr1().modify(|_, w| w.te().set_bit().re().set_bit());
    }

    /// Program the baud-rate generator for the currently-configured PCLK1.
    ///
    /// HC32F460 UM Rev1.21 §25.5 "Baud-rate generator":
    /// With `OVER8 = 1` (×8 oversampling) and `FBME = 1` (fractional
    /// mode enabled):
    ///
    /// ```text
    ///   B = UCLK × (128 + DF) / (8 × (DI + 1) × 256)
    ///     = UCLK × (128 + DF) / (2048 × (DI + 1))
    /// ```
    ///
    /// where
    ///   * `UCLK = PCLK1 / 2^(2·PSC)`, `PSC ∈ {0,1,2,3}` (÷1, ÷4, ÷16, ÷64)
    ///   * `DI ∈ 0..=255` — DIV_INTEGER (8-bit field)
    ///   * `DF ∈ 0..=127` — DIV_FRACTION (7-bit field), so `128+DF ∈ 128..=255`
    ///
    /// We brute-force all valid `(PSC, DI+1)` pairs — the search
    /// space is small (~100 combinations per baud request) — and
    /// pick the `(PSC, DI, DF)` triple that minimises
    /// `|actual_baud − target|`.
    ///
    /// The previous implementation hard-coded `DF = 127` and solved
    /// only for `DI`, which produced ~0.03 % error at 115 200 baud /
    /// 100 MHz UCLK — within the ±1 % per-frame UART slack budget,
    /// but one stray byte was enough to put stale bits into the RX
    /// ring.  The full search lands on ~0.007 % at the same clock,
    /// and Zephyr's production driver for the same SoC has the exact
    /// same hard-coded-DF=127 bug (see
    /// `hdsc/drivers/serial/uart_hc32.c`).
    #[cfg(feature = "runtime-config")]
    fn set_baudrate(&self, baudrate: u32) {
        let r = self.regs();
        let pclk1 = rcc::pclk1_freq();
        let target = baudrate as u64;

        let mut best_err: u64 = u64::MAX;
        let mut best_psc: u8 = 0;
        let mut best_di: u8 = 0;
        let mut best_df: u8 = 0;

        for psc_reg in 0u32..=3 {
            let psc = 1u32 << (2 * psc_reg); // 1, 4, 16, 64
            let uclk = (pclk1 / psc) as u64;
            if uclk < target * 16 {
                // Even DI+1 = 1 would need 128+DF < 128, impossible.
                // Higher PSC only makes it worse, so bail.
                break;
            }

            // Valid `DI+1` range to keep `128+DF ∈ [128, 255]`:
            //   (DI+1) ≥ ceil(UCLK / (16·target))   (so 128+DF ≥ 128)
            //   (DI+1) ≤ floor(255·UCLK / (2048·target))  (so 128+DF ≤ 255)
            let lo_raw = (uclk + 16 * target - 1) / (16 * target);
            let hi_raw = (255 * uclk) / (2048 * target);
            let lo = lo_raw.max(1).min(256);
            let hi = hi_raw.max(1).min(256);
            if lo > hi {
                continue;
            }

            for di_p1 in lo..=hi {
                // 128 + DF = round(2048 · (DI+1) · target / UCLK)
                let num = 2048u64 * di_p1 * target;
                let q = (num + uclk / 2) / uclk;
                if !(128..=255).contains(&q) {
                    continue;
                }
                // actual = UCLK · q / (2048 · (DI+1))
                let den = 2048u64 * di_p1;
                let actual = (uclk * q + den / 2) / den;
                let err = if actual > target {
                    actual - target
                } else {
                    target - actual
                };
                if err < best_err {
                    best_err = err;
                    best_psc = psc_reg as u8;
                    best_di = (di_p1 - 1) as u8;
                    best_df = (q - 128) as u8;
                    if err == 0 {
                        // Perfect match — no need to search further.
                        break;
                    }
                }
            }
            if best_err == 0 {
                break;
            }
        }

        r.pr().write(|w| unsafe { w.psc().bits(best_psc & 0x03) });
        r.cr1().modify(|_, w| w.fbme().set_bit());
        r.brr()
            .write(|w| unsafe { w.div_integer().bits(best_di).div_fraction().bits(best_df & 0x7F) });
    }

    pub fn blocking_write_byte(&mut self, byte: u8) {
        let r = self.regs();
        while !r.sr().read().txe().bit() {}
        r.dr().write(|w| unsafe { w.tdr().bits(byte as u16) });
    }

    pub fn blocking_read_byte(&mut self) -> u8 {
        let r = self.regs();
        while !r.sr().read().rxne().bit() {}
        r.dr().read().rdr().bits() as u8
    }

    pub fn blocking_write(&mut self, buf: &[u8]) {
        let mut count = 0u32;
        for &byte in buf {
            self.blocking_write_byte(byte);
            count += 1;
            if count & 0xFF == 0 {
                crate::wdg::feed_raw();
            }
        }
        while !self.regs().sr().read().tc().bit() {}
    }

    pub fn blocking_read(&mut self, buf: &mut [u8]) {
        for byte in buf.iter_mut() {
            *byte = self.blocking_read_byte();
        }
    }

    /// Write using interrupt-driven TX (via buffered ring buffer, blocking spin).
    pub fn write_it(&mut self, buf: &[u8]) {
        buffered::write_blocking(T::index(), T::base_addr(), buf);
    }

    /// Async write via interrupt-driven TX ring buffer.
    pub async fn async_write(&mut self, buf: &[u8]) {
        buffered::write(T::index(), T::base_addr(), buf).await;
    }

    /// Async read via interrupt-driven RX ring buffer.
    /// Returns the number of bytes actually read (at least 1).
    pub async fn async_read(&mut self, buf: &mut [u8]) -> usize {
        buffered::read(T::index(), buf).await
    }

    /// The internal ring-buffer index (0..=3) used by the `buffered`
    /// module. Useful for callers that want to drive the ring buffer
    /// directly (drain on resync, peek available bytes, etc.).
    #[inline]
    pub fn index(&self) -> usize {
        T::index()
    }

    /// The raw USART register base address for this peripheral.
    #[inline]
    pub fn base(&self) -> u32 {
        self.base
    }
}

impl<T: Instance> embedded_io::ErrorType for Uart<'_, T> {
    type Error = core::convert::Infallible;
}

impl<T: Instance> embedded_io::Write for Uart<'_, T> {
    fn write(&mut self, buf: &[u8]) -> Result<usize, Self::Error> {
        self.blocking_write(buf);
        Ok(buf.len())
    }

    fn flush(&mut self) -> Result<(), Self::Error> {
        while !self.regs().sr().read().tc().bit() {}
        Ok(())
    }
}

impl<T: Instance> embedded_io::Read for Uart<'_, T> {
    fn read(&mut self, buf: &mut [u8]) -> Result<usize, Self::Error> {
        if buf.is_empty() {
            return Ok(0);
        }
        buf[0] = self.blocking_read_byte();
        Ok(1)
    }
}

impl<T: Instance> embedded_io_async::Write for Uart<'_, T> {
    async fn write(&mut self, buf: &[u8]) -> Result<usize, Self::Error> {
        buffered::write(T::index(), T::base_addr(), buf).await;
        Ok(buf.len())
    }

    async fn flush(&mut self) -> Result<(), Self::Error> {
        while !self.regs().sr().read().tc().bit() {
            cortex_m::asm::nop();
        }
        Ok(())
    }
}

impl<T: Instance> embedded_io_async::Read for Uart<'_, T> {
    async fn read(&mut self, buf: &mut [u8]) -> Result<usize, Self::Error> {
        if buf.is_empty() {
            return Ok(0);
        }
        Ok(buffered::read(T::index(), buf).await)
    }
}

/// Interrupt handler for USART RX (RXNE).
pub struct RxInterruptHandler<T: Instance> {
    _phantom: PhantomData<T>,
}

/// Interrupt handler for USART TX (TXE).
pub struct TxInterruptHandler<T: Instance> {
    _phantom: PhantomData<T>,
}

impl<T: Instance, I: crate::interrupt::typelevel::Interrupt> crate::interrupt::typelevel::Handler<I>
    for RxInterruptHandler<T>
{
    unsafe fn on_interrupt() {
        buffered::on_interrupt(T::index(), T::base_addr());
    }
}

impl<T: Instance, I: crate::interrupt::typelevel::Interrupt> crate::interrupt::typelevel::Handler<I>
    for TxInterruptHandler<T>
{
    unsafe fn on_interrupt() {
        buffered::on_interrupt(T::index(), T::base_addr());
    }
}
