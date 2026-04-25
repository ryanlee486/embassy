//! SPI master driver for HDSC HC32F460.
//!
//! Mirrors the production Zephyr `spi_hc32` driver (`hdsc/drivers/spi/spi_hc32.c`)
//! with `CONFIG_SPI_HC32_USE_HW_SS=y`:
//!
//! * The SPI peripheral is configured in **hardware NSS mode** (`SPIMDS=0`,
//!   4-wire) with SS0 selected (`CFG2.SSA=00`) and active-low polarity
//!   (`CFG1.SS0PV=0`). The hardware NSS output goes to the chip's internal SS0
//!   line, which is *not* muxed onto a real pin — so the actual chip-select
//!   signal is a regular GPIO that the driver toggles in software, exactly the
//!   same pattern Zephyr uses via `spi_context_cs_control`.
//!
//! * DMA is purely AOS-trigger driven: there is no "DMA enable" bit on
//!   HC32F460 SPI. The TX channel is triggered by the `SPTI` event (TX buffer
//!   empty) and the RX channel by `SPRI` (RX buffer full). Both events are
//!   *edge*-triggered, so DMA must be armed *before* SPI is enabled — enabling
//!   SPI causes `TDEF` to transition `0→1` which fires the first `SPTI` event
//!   and starts the DMA TX cascade.
//!
//! Three constructors are provided:
//!
//! * [`Spi::new`] — blocking-only.
//! * [`Spi::new_dma`] — async DMA backend (default for high-throughput).
//! * [`Spi::new_interrupt`] — async interrupt backend (byte-at-a-time).
//!
//! All three take the chip-select GPIO pin and own it for the lifetime of the
//! driver. Pin alternate-function numbers are resolved internally via the
//! [`SckPin`], [`MosiPin`] and [`MisoPin`] type-level traits, so callers only
//! supply the raw GPIO peripherals. The driver implements both the blocking
//! and async [`embedded_hal::spi::SpiDevice`] traits, so it can drive higher
//! level abstractions (e.g. `spi-nor-async`) directly without any extra bus
//! wrapper.

use core::future::poll_fn;
use core::marker::PhantomData;
use core::sync::atomic::{AtomicU8, Ordering};
use core::task::Poll;

use embassy_hal_internal::{Peri, PeripheralType};
use embassy_sync::waitqueue::AtomicWaker;

use crate::gpio::{self, GpioPin, Level, Output, OutputType};
#[cfg(feature = "runtime-config")]
use crate::gpio::{Mode, Pull};
use crate::rcc;

#[cfg(dma)]
use crate::dma;

// ---- Register offsets / bits -------------------------------------------------

const DR_OFFSET: usize = 0x00;
const CR1_OFFSET: usize = 0x04;
const CFG1_OFFSET: usize = 0x0C;
const SR_OFFSET: usize = 0x14;
const CFG2_OFFSET: usize = 0x18;

// CR1
#[allow(unused)]
const CR1_SPIMDS: u32 = 1 << 0; // 0 = NSS_HARD (4-wire), 1 = NSS_SOFT (3-wire)
#[cfg(feature = "runtime-config")]
const CR1_MSTR: u32 = 1 << 3;
const CR1_SPE: u32 = 1 << 6;
const CR1_EIE: u32 = 1 << 8;
const CR1_TXIE: u32 = 1 << 9;
const CR1_RXIE: u32 = 1 << 10;

// CFG1: leaving SS0PV..SS3PV as 0 selects active-low for each SSn pin.
// SPRDTD=0 means "read DR returns RX shift register" (normal full-duplex).

// CFG2 layout: CPHA(0) CPOL(1) MBR[4:2] SSA[6:5] DSIZE[11:8] LSBF(12) ...
#[cfg(feature = "runtime-config")]
const CFG2_CPHA: u32 = 1 << 0;
#[cfg(feature = "runtime-config")]
const CFG2_CPOL: u32 = 1 << 1;
#[cfg(feature = "runtime-config")]
const CFG2_LSBF: u32 = 1 << 12;
#[cfg(feature = "runtime-config")]
const CFG2_DSIZE_8BIT: u32 = 0x4 << 8;

// SR
const SR_OVRERF: u32 = 1 << 0;
const SR_IDLNF: u32 = 1 << 1; // 1 = busy / not idle
const SR_MODFERF: u32 = 1 << 2;
const SR_PERF: u32 = 1 << 3;
const SR_UDRERF: u32 = 1 << 4;
const SR_TDEF: u32 = 1 << 5; // 1 = TX buffer empty
const SR_RDFF: u32 = 1 << 7; // 1 = RX buffer full

const SR_ERR_MASK: u32 = SR_OVRERF | SR_MODFERF | SR_PERF | SR_UDRERF;
const SR_CLEAR_ALL: u32 = SR_ERR_MASK | SR_TDEF | SR_RDFF;

// ---- Public config -----------------------------------------------------------

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum ClockPolarity {
    IdleLow,
    IdleHigh,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum ClockPhase {
    CaptureOnFirstEdge,
    CaptureOnSecondEdge,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum BitOrder {
    MsbFirst,
    LsbFirst,
}

pub struct Config {
    pub clock_polarity: ClockPolarity,
    pub clock_phase: ClockPhase,
    pub bit_order: BitOrder,
    /// Desired SCK frequency in Hz. The driver picks the largest MBR
    /// prescaler that yields `<= frequency` from PCLK1.
    pub frequency: u32,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            clock_polarity: ClockPolarity::IdleLow,
            clock_phase: ClockPhase::CaptureOnFirstEdge,
            bit_order: BitOrder::MsbFirst,
            frequency: 1_000_000,
        }
    }
}

// ---- Error type --------------------------------------------------------------

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SpiError {
    Overrun,
    ModeFault,
    Parity,
    Underrun,
    Bus,
}

impl embedded_hal::spi::Error for SpiError {
    fn kind(&self) -> embedded_hal::spi::ErrorKind {
        match self {
            SpiError::Overrun => embedded_hal::spi::ErrorKind::Overrun,
            SpiError::ModeFault => embedded_hal::spi::ErrorKind::ModeFault,
            _ => embedded_hal::spi::ErrorKind::Other,
        }
    }
}

// ---- Instance / pin traits ---------------------------------------------------

pub(crate) trait SealedInstance {
    fn base_addr() -> u32;
    fn fcg_reg() -> u32;
    fn fcg_bit() -> u32;
    /// 0-based runtime index used to dispatch into per-instance waker arrays.
    fn index() -> usize;
    /// AOS event source that fires when the TX buffer is empty (`SPTI`).
    fn tx_dma_source() -> u32;
    /// AOS event source that fires when the RX buffer is full (`SPRI`).
    fn rx_dma_source() -> u32;
    fn tx_irq() -> u16;
    fn rx_irq() -> u16;
    fn err_irq() -> u16;
    fn tx_src() -> u32;
    fn rx_src() -> u32;
    fn err_src() -> u32;
}

#[allow(private_bounds)]
pub trait Instance: SealedInstance + PeripheralType + 'static {}

/// Type-safe SCK pin trait. Carries the alternate-function number for `T`.
pub trait SckPin<T: Instance>: GpioPin {
    fn af() -> u8;
}

/// Type-safe MOSI pin trait. Carries the alternate-function number for `T`.
pub trait MosiPin<T: Instance>: GpioPin {
    fn af() -> u8;
}

/// Type-safe MISO pin trait. Carries the alternate-function number for `T`.
pub trait MisoPin<T: Instance>: GpioPin {
    fn af() -> u8;
}

macro_rules! impl_spi {
    ($name:ident, $base:expr, $fcg_reg:expr, $fcg_bit:expr, $idx:expr,
     $tx_src:expr, $rx_src:expr, $err_src:expr,
     $tx_irq:expr, $rx_irq:expr, $err_irq:expr) => {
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
            fn tx_dma_source() -> u32 {
                $tx_src
            }
            fn rx_dma_source() -> u32 {
                $rx_src
            }
            fn tx_irq() -> u16 {
                $tx_irq
            }
            fn rx_irq() -> u16 {
                $rx_irq
            }
            fn err_irq() -> u16 {
                $err_irq
            }
            fn tx_src() -> u32 {
                $tx_src
            }
            fn rx_src() -> u32 {
                $rx_src
            }
            fn err_src() -> u32 {
                $err_src
            }
        }
        impl Instance for crate::chips::hc32f460::peripherals::$name {}
    };
}

macro_rules! impl_spi_pin {
    (sck, $pin:ident, $spi:ident, $af:expr) => {
        impl SckPin<crate::chips::hc32f460::peripherals::$spi> for crate::chips::hc32f460::peripherals::$pin {
            fn af() -> u8 {
                $af
            }
        }
    };
    (mosi, $pin:ident, $spi:ident, $af:expr) => {
        impl MosiPin<crate::chips::hc32f460::peripherals::$spi> for crate::chips::hc32f460::peripherals::$pin {
            fn af() -> u8 {
                $af
            }
        }
    };
    (miso, $pin:ident, $spi:ident, $af:expr) => {
        impl MisoPin<crate::chips::hc32f460::peripherals::$spi> for crate::chips::hc32f460::peripherals::$pin {
            fn af() -> u8 {
                $af
            }
        }
    };
}

// AOS event sources from the HC32F460 DDL (hc32f460.h):
//   SPI1: SPRI=299, SPTI=300, SPII=301, SPEI=302
//   SPI3: SPRI=309, SPTI=310, SPII=311, SPEI=312
// The PAC names are mislabelled — we use numeric literals instead.
//
// Dedicated INTC IRQ lines (not claimed by other drivers in DefaultIrqs):
//   SPI1: TX=INT013, RX=INT014, ERR=INT012
//   SPI3: TX=INT016, RX=INT017, ERR=INT015
impl_spi!(SPI1, 0x4001_C000, 1, 16, 0, 300, 299, 302, 13, 14, 12);
impl_spi!(SPI3, 0x4002_0000, 1, 18, 1, 310, 309, 312, 16, 17, 15);

// Pin-AF mappings from `hc32f460xe-pinctrl.dtsi`.
impl_spi_pin!(sck, PA5, SPI1, 43);
impl_spi_pin!(miso, PA6, SPI1, 41);
impl_spi_pin!(mosi, PA7, SPI1, 40);
impl_spi_pin!(sck, PB13, SPI3, 43);
impl_spi_pin!(miso, PB14, SPI3, 41);
impl_spi_pin!(mosi, PB15, SPI3, 40);

// ---- Backend -----------------------------------------------------------------

#[derive(Clone, Copy, PartialEq, Eq)]
enum Backend {
    Blocking,
    Dma { tx_ch: u8, rx_ch: u8 },
    Interrupt,
}

// ---- Wakers / flags for interrupt mode ---------------------------------------

pub(crate) const SPI_COUNT: usize = 2;
static SPI_TX_WAKERS: [AtomicWaker; SPI_COUNT] = [const { AtomicWaker::new() }; SPI_COUNT];
static SPI_RX_WAKERS: [AtomicWaker; SPI_COUNT] = [const { AtomicWaker::new() }; SPI_COUNT];
static SPI_ERR_WAKERS: [AtomicWaker; SPI_COUNT] = [const { AtomicWaker::new() }; SPI_COUNT];
static SPI_ERR_FLAGS: [AtomicU8; SPI_COUNT] = [const { AtomicU8::new(0) }; SPI_COUNT];

// ---- Driver ------------------------------------------------------------------

pub struct Spi<'d, T: Instance> {
    _phantom: PhantomData<&'d mut T>,
    base: u32,
    backend: Backend,
    cs: Output<'d>,
}

#[cfg(feature = "static-config")]
#[derive(Clone, Copy)]
struct StaticSpiConfig {
    sck_port: u8,
    sck_pin: u8,
    sck_pcr: u16,
    sck_pfsr: u16,
    mosi_port: u8,
    mosi_pin: u8,
    mosi_pcr: u16,
    mosi_pfsr: u16,
    miso_port: u8,
    miso_pin: u8,
    miso_pcr: u16,
    miso_pfsr: u16,
    cfg1: u32,
    cfg2: u32,
    cr1_init: u32,
    tx_dma_source: u32,
    rx_dma_source: u32,
}

#[cfg(feature = "static-config")]
fn static_spi_config(base: u32) -> Option<StaticSpiConfig> {
    match base {
        0x4001_C000 if crate::board_config::spi1::ENABLED => Some(StaticSpiConfig {
            sck_port: crate::board_config::spi1::SCK_PORT,
            sck_pin: crate::board_config::spi1::SCK_PIN,
            sck_pcr: crate::board_config::spi1::SCK_PCR,
            sck_pfsr: crate::board_config::spi1::SCK_PFSR,
            mosi_port: crate::board_config::spi1::MOSI_PORT,
            mosi_pin: crate::board_config::spi1::MOSI_PIN,
            mosi_pcr: crate::board_config::spi1::MOSI_PCR,
            mosi_pfsr: crate::board_config::spi1::MOSI_PFSR,
            miso_port: crate::board_config::spi1::MISO_PORT,
            miso_pin: crate::board_config::spi1::MISO_PIN,
            miso_pcr: crate::board_config::spi1::MISO_PCR,
            miso_pfsr: crate::board_config::spi1::MISO_PFSR,
            cfg1: crate::board_config::spi1::CFG1,
            cfg2: crate::board_config::spi1::CFG2,
            cr1_init: crate::board_config::spi1::CR1_INIT,
            tx_dma_source: crate::board_config::spi1::TX_DMA_SOURCE,
            rx_dma_source: crate::board_config::spi1::RX_DMA_SOURCE,
        }),
        _ => None,
    }
}

/// Pick the largest `MBR` prescaler such that `pclk1 / 2^(mbr+1) <= target`.
/// The user manual says baudrate = `f_pclk / 2^(MBR+1)`, MBR = 0..7.
#[cfg(feature = "runtime-config")]
fn compute_mbr(pclk1: u32, target_freq: u32) -> u8 {
    for mbr in 0u8..8 {
        let div = 2u32 << mbr;
        if pclk1 / div <= target_freq {
            return mbr;
        }
    }
    7
}

impl<'d, T: Instance> Spi<'d, T> {
    /// Blocking-only SPI master.
    pub fn new<SCK: SckPin<T>, MOSI: MosiPin<T>, MISO: MisoPin<T>>(
        _spi: Peri<'d, T>,
        sck_pin: Peri<'d, SCK>,
        mosi_pin: Peri<'d, MOSI>,
        miso_pin: Peri<'d, MISO>,
        cs_pin: Peri<'d, impl GpioPin>,
        config: Config,
    ) -> Self {
        Self::configure_common::<SCK, MOSI, MISO>(sck_pin, mosi_pin, miso_pin, &config);
        // CS is active-low, so start it deasserted (high).
        let cs = Output::new(cs_pin, Level::High, OutputType::PushPull);
        Self {
            _phantom: PhantomData,
            base: T::base_addr(),
            backend: Backend::Blocking,
            cs,
        }
    }

    /// Async DMA-backed SPI master. Per the C1 devicetree (`spi1` →
    /// `&dma2 2 / &dma2 3`), `SPI1` should pair with `DMA2_CH2` (tx) and
    /// `DMA2_CH3` (rx).
    #[cfg(dma)]
    pub fn new_dma<SCK: SckPin<T>, MOSI: MosiPin<T>, MISO: MisoPin<T>, TX: dma::Channel, RX: dma::Channel>(
        _spi: Peri<'d, T>,
        sck_pin: Peri<'d, SCK>,
        mosi_pin: Peri<'d, MOSI>,
        miso_pin: Peri<'d, MISO>,
        cs_pin: Peri<'d, impl GpioPin>,
        tx_dma: Peri<'d, TX>,
        rx_dma: Peri<'d, RX>,
        config: Config,
    ) -> Self {
        Self::configure_common::<SCK, MOSI, MISO>(sck_pin, mosi_pin, miso_pin, &config);

        let tx_ch = (*tx_dma).global_index() as u8;
        let rx_ch = (*rx_dma).global_index() as u8;
        unsafe {
            #[cfg(feature = "static-config")]
            if let Some(static_config) = static_spi_config(T::base_addr()) {
                dma::set_trigger_source(tx_ch as usize, static_config.tx_dma_source);
                dma::set_trigger_source(rx_ch as usize, static_config.rx_dma_source);
            } else {
                dma::set_trigger_source(tx_ch as usize, T::tx_dma_source());
                dma::set_trigger_source(rx_ch as usize, T::rx_dma_source());
            }

            #[cfg(not(feature = "static-config"))]
            {
                dma::set_trigger_source(tx_ch as usize, T::tx_dma_source());
                dma::set_trigger_source(rx_ch as usize, T::rx_dma_source());
            }
        }
        // We've taken full ownership for the driver's lifetime.
        core::mem::forget((tx_dma, rx_dma));

        let cs = Output::new(cs_pin, Level::High, OutputType::PushPull);
        Self {
            _phantom: PhantomData,
            base: T::base_addr(),
            backend: Backend::Dma { tx_ch, rx_ch },
            cs,
        }
    }

    /// Async interrupt-backed SPI master (one byte per IRQ pair).
    pub fn new_interrupt<SCK: SckPin<T>, MOSI: MosiPin<T>, MISO: MisoPin<T>>(
        _spi: Peri<'d, T>,
        sck_pin: Peri<'d, SCK>,
        mosi_pin: Peri<'d, MOSI>,
        miso_pin: Peri<'d, MISO>,
        cs_pin: Peri<'d, impl GpioPin>,
        irq_priority: u8,
        config: Config,
    ) -> Self {
        Self::configure_common::<SCK, MOSI, MISO>(sck_pin, mosi_pin, miso_pin, &config);
        unsafe {
            crate::intc::irq_setup(T::tx_irq(), T::tx_src(), irq_priority);
            crate::intc::irq_setup(T::rx_irq(), T::rx_src(), irq_priority);
            crate::intc::irq_setup(T::err_irq(), T::err_src(), irq_priority);
        }
        let cs = Output::new(cs_pin, Level::High, OutputType::PushPull);
        Self {
            _phantom: PhantomData,
            base: T::base_addr(),
            backend: Backend::Interrupt,
            cs,
        }
    }

    fn configure_common<SCK: SckPin<T>, MOSI: MosiPin<T>, MISO: MisoPin<T>>(
        sck_pin: Peri<'d, SCK>,
        mosi_pin: Peri<'d, MOSI>,
        miso_pin: Peri<'d, MISO>,
        config: &Config,
    ) {
        #[cfg(feature = "static-config")]
        if let Some(static_config) = static_spi_config(T::base_addr()) {
            let _ = (sck_pin, mosi_pin, miso_pin, config);

            rcc::enable_peripheral(T::fcg_reg(), 1 << T::fcg_bit());
            gpio::configure_pin_raw(
                gpio::port_from_index(static_config.sck_port),
                static_config.sck_pin,
                static_config.sck_pcr,
                static_config.sck_pfsr,
            );
            gpio::configure_pin_raw(
                gpio::port_from_index(static_config.mosi_port),
                static_config.mosi_pin,
                static_config.mosi_pcr,
                static_config.mosi_pfsr,
            );
            gpio::configure_pin_raw(
                gpio::port_from_index(static_config.miso_port),
                static_config.miso_pin,
                static_config.miso_pcr,
                static_config.miso_pfsr,
            );

            let base = T::base_addr();
            unsafe {
                core::ptr::write_volatile((base as usize + CR1_OFFSET) as *mut u32, 0);
                core::ptr::write_volatile((base as usize + CFG1_OFFSET) as *mut u32, static_config.cfg1);
                core::ptr::write_volatile((base as usize + CFG2_OFFSET) as *mut u32, static_config.cfg2);
                core::ptr::write_volatile((base as usize + CR1_OFFSET) as *mut u32, static_config.cr1_init);
            }
            return;
        }

        #[cfg(feature = "runtime-config")]
        {
            rcc::enable_peripheral(T::fcg_reg(), 1 << T::fcg_bit());

            gpio::configure_pin(
                sck_pin.port(),
                sck_pin.pin(),
                Mode::Alternate(SCK::af()),
                Pull::None,
                OutputType::PushPull,
            );
            gpio::configure_pin(
                mosi_pin.port(),
                mosi_pin.pin(),
                Mode::Alternate(MOSI::af()),
                Pull::None,
                OutputType::PushPull,
            );
            gpio::configure_pin(
                miso_pin.port(),
                miso_pin.pin(),
                Mode::Alternate(MISO::af()),
                Pull::Up,
                OutputType::PushPull,
            );

            let base = T::base_addr();

            // Disable SPI before reconfiguring.
            unsafe {
                core::ptr::write_volatile((base as usize + CR1_OFFSET) as *mut u32, 0);
            }

            // CFG1: leave SS0PV..SS3PV at 0 -> all SS pins active-low.
            unsafe {
                core::ptr::write_volatile((base as usize + CFG1_OFFSET) as *mut u32, 0);
            }

            // CFG2: MBR | CPHA | CPOL | LSBF | DSIZE=8bit | SSA=00 (SS0).
            let mbr = compute_mbr(rcc::pclk1_freq(), config.frequency);
            let mut cfg2: u32 = 0;
            if config.clock_phase == ClockPhase::CaptureOnSecondEdge {
                cfg2 |= CFG2_CPHA;
            }
            if config.clock_polarity == ClockPolarity::IdleHigh {
                cfg2 |= CFG2_CPOL;
            }
            cfg2 |= ((mbr as u32) & 0x7) << 2;
            cfg2 |= CFG2_DSIZE_8BIT;
            if config.bit_order == BitOrder::LsbFirst {
                cfg2 |= CFG2_LSBF;
            }
            unsafe {
                core::ptr::write_volatile((base as usize + CFG2_OFFSET) as *mut u32, cfg2);
            }

            // CR1: master mode, NSS_HARD (SPIMDS=0), SPE off until first transfer.
            unsafe {
                core::ptr::write_volatile((base as usize + CR1_OFFSET) as *mut u32, CR1_MSTR);
            }
            return;
        }

        #[cfg(not(feature = "runtime-config"))]
        {
            panic!("SPI instance is not enabled in the static board config");
        }
    }

    // ------------- Low-level register helpers -------------

    #[inline(always)]
    fn read_reg(&self, offset: usize) -> u32 {
        unsafe { core::ptr::read_volatile((self.base as usize + offset) as *const u32) }
    }
    #[inline(always)]
    fn write_reg(&self, offset: usize, val: u32) {
        unsafe { core::ptr::write_volatile((self.base as usize + offset) as *mut u32, val) }
    }
    fn modify_reg(&self, offset: usize, f: impl FnOnce(u32) -> u32) {
        let v = self.read_reg(offset);
        self.write_reg(offset, f(v));
    }

    fn spi_enable(&self) {
        self.modify_reg(CR1_OFFSET, |v| v | CR1_SPE);
    }
    fn spi_disable(&self) {
        self.modify_reg(CR1_OFFSET, |v| v & !CR1_SPE);
    }

    /// Clear `TDEF | RDFF | <error bits>` from SR. Mirrors Zephyr's
    /// `spi_hc32_status_clear`. Critical before re-enabling SPI when DMA is
    /// armed: enabling SPI then drives `TDEF` `0→1`, which fires the
    /// edge-triggered SPTI event the DMA TX channel is waiting for.
    fn clear_status(&self) {
        let sr = self.read_reg(SR_OFFSET);
        if sr & SR_CLEAR_ALL != 0 {
            self.write_reg(SR_OFFSET, sr & !SR_CLEAR_ALL);
        }
    }

    fn flush_rx(&self) {
        while self.read_reg(SR_OFFSET) & SR_RDFF != 0 {
            let _ = self.read_reg(DR_OFFSET);
        }
    }

    fn wait_idle(&self) {
        // IDLNF=1 means busy. Wait for it to drop.
        while self.read_reg(SR_OFFSET) & SR_IDLNF != 0 {}
    }

    fn cs_assert(&mut self) {
        // Active-low CS: drive low.
        let _ = self.cs.set_low();
    }
    fn cs_deassert(&mut self) {
        let _ = self.cs.set_high();
    }

    // ------------- Blocking raw bus ops (no CS toggling) -------------

    fn raw_blocking_transfer(&mut self, read: &mut [u8], write: &[u8]) {
        self.spi_disable();
        self.flush_rx();
        self.clear_status();
        self.spi_enable();

        let len = read.len().max(write.len());
        for i in 0..len {
            let tx = if i < write.len() { write[i] } else { 0xFF };
            while self.read_reg(SR_OFFSET) & SR_TDEF == 0 {}
            self.write_reg(DR_OFFSET, tx as u32);
            while self.read_reg(SR_OFFSET) & SR_RDFF == 0 {}
            let rx = (self.read_reg(DR_OFFSET) & 0xFF) as u8;
            if i < read.len() {
                read[i] = rx;
            }
        }
        self.wait_idle();
        self.spi_disable();
    }

    fn raw_blocking_write(&mut self, data: &[u8]) {
        self.spi_disable();
        self.flush_rx();
        self.clear_status();
        self.spi_enable();
        for &byte in data {
            while self.read_reg(SR_OFFSET) & SR_TDEF == 0 {}
            self.write_reg(DR_OFFSET, byte as u32);
            while self.read_reg(SR_OFFSET) & SR_RDFF == 0 {}
            let _ = self.read_reg(DR_OFFSET);
        }
        self.wait_idle();
        self.spi_disable();
    }

    fn raw_blocking_read(&mut self, data: &mut [u8]) {
        self.spi_disable();
        self.flush_rx();
        self.clear_status();
        self.spi_enable();
        for byte in data.iter_mut() {
            while self.read_reg(SR_OFFSET) & SR_TDEF == 0 {}
            self.write_reg(DR_OFFSET, 0xFF);
            while self.read_reg(SR_OFFSET) & SR_RDFF == 0 {}
            *byte = (self.read_reg(DR_OFFSET) & 0xFF) as u8;
        }
        self.wait_idle();
        self.spi_disable();
    }

    fn raw_blocking_transfer_in_place(&mut self, data: &mut [u8]) {
        self.spi_disable();
        self.flush_rx();
        self.clear_status();
        self.spi_enable();
        for byte in data.iter_mut() {
            while self.read_reg(SR_OFFSET) & SR_TDEF == 0 {}
            self.write_reg(DR_OFFSET, *byte as u32);
            while self.read_reg(SR_OFFSET) & SR_RDFF == 0 {}
            *byte = (self.read_reg(DR_OFFSET) & 0xFF) as u8;
        }
        self.wait_idle();
        self.spi_disable();
    }

    // ------------- Async raw bus ops (no CS toggling) -------------

    async fn raw_async_transfer(&mut self, read: &mut [u8], write: &[u8]) -> Result<(), SpiError> {
        match self.backend {
            Backend::Blocking => {
                self.raw_blocking_transfer(read, write);
                Ok(())
            }
            #[cfg(dma)]
            Backend::Dma { tx_ch, rx_ch } => self.dma_transfer(read, write, tx_ch as usize, rx_ch as usize).await,
            #[cfg(not(dma))]
            Backend::Dma { .. } => unreachable!(),
            Backend::Interrupt => self.irq_transfer(read, write).await,
        }
    }

    async fn raw_async_write(&mut self, data: &[u8]) -> Result<(), SpiError> {
        let mut dummy: [u8; 0] = [];
        self.raw_async_transfer(&mut dummy, data).await
    }

    async fn raw_async_read(&mut self, data: &mut [u8]) -> Result<(), SpiError> {
        let dummy: [u8; 0] = [];
        self.raw_async_transfer(data, &dummy).await
    }

    async fn raw_async_transfer_in_place(&mut self, data: &mut [u8]) -> Result<(), SpiError> {
        match self.backend {
            Backend::Blocking => {
                self.raw_blocking_transfer_in_place(data);
                Ok(())
            }
            #[cfg(dma)]
            Backend::Dma { .. } => {
                let mut tmp = [0u8; 64];
                let mut off = 0;
                while off < data.len() {
                    let chunk = core::cmp::min(tmp.len(), data.len() - off);
                    tmp[..chunk].copy_from_slice(&data[off..off + chunk]);
                    self.raw_async_transfer(&mut data[off..off + chunk], &tmp[..chunk])
                        .await?;
                    off += chunk;
                }
                Ok(())
            }
            Backend::Interrupt => {
                for byte in data.iter_mut() {
                    let mut rx = [0u8; 1];
                    let tx = [*byte; 1];
                    self.raw_async_transfer(&mut rx, &tx).await?;
                    *byte = rx[0];
                }
                Ok(())
            }
        }
    }

    // ------------- DMA transfer -------------

    #[cfg(dma)]
    async fn dma_transfer(
        &mut self,
        read: &mut [u8],
        write: &[u8],
        tx_ch: usize,
        rx_ch: usize,
    ) -> Result<(), SpiError> {
        let len = read.len().max(write.len());
        if len == 0 {
            return Ok(());
        }

        let dr_addr = self.base + DR_OFFSET as u32;
        let mut dummy_rx: u8 = 0;
        let dummy_tx: u8 = 0xFF;

        let mut done = 0usize;
        while done < len {
            // Stay within DMA's 16-bit transfer count and within both buffers.
            let mut chunk = core::cmp::min(len - done, 65_535);
            if done < read.len() {
                chunk = core::cmp::min(chunk, read.len() - done);
            }
            if done < write.len() {
                chunk = core::cmp::min(chunk, write.len() - done);
            }

            // RX channel: peripheral DR -> memory (or dummy).
            let dinc_bits: u32 = if done < read.len() { 1 << 2 } else { 0 };
            let rx_dst: u32 = if done < read.len() {
                read.as_mut_ptr() as u32 + done as u32
            } else {
                &mut dummy_rx as *mut u8 as u32
            };
            // CHCTL: IE=1 (bit 12) | DINC (bits[3:2]) | SINC=0 | HSIZE=byte.
            let rx_chctl = (1 << 12) | dinc_bits;

            // TX channel: memory (or dummy) -> peripheral DR.
            let sinc_bits: u32 = if done < write.len() { 1 } else { 0 };
            let tx_src: u32 = if done < write.len() {
                write.as_ptr() as u32 + done as u32
            } else {
                &dummy_tx as *const u8 as u32
            };
            let tx_chctl = (1 << 12) | sinc_bits;

            // Make sure SPI is disabled while we arm DMA so its TDEF stays at 0.
            self.spi_disable();

            unsafe {
                // Clear any stale TC latch for these channels before arming.
                // HC32's INTC edge-detects the DMA TC signal; if TC was already
                // set from a prior transfer (or MCUBoot) we'd miss the new
                // 0→1 transition.
                dma::clear_tc_flag(tx_ch);
                dma::clear_tc_flag(rx_ch);

                dma::configure_channel(rx_ch, dr_addr, rx_dst, 1, chunk as u16, rx_chctl);
                dma::configure_channel(tx_ch, tx_src, dr_addr, 1, chunk as u16, tx_chctl);
                // Re-route AOS triggers (constructor did this once already, but
                // be defensive: shared peripherals could have rewritten them).
                dma::set_trigger_source(tx_ch, T::tx_dma_source());
                dma::set_trigger_source(rx_ch, T::rx_dma_source());
            }

            dma::CHANNEL_COMPLETE[rx_ch].store(false, Ordering::Relaxed);
            dma::CHANNEL_COMPLETE[tx_ch].store(false, Ordering::Relaxed);

            // RX armed first so we don't drop the first received byte.
            unsafe {
                dma::channel_enable(rx_ch);
                dma::channel_enable(tx_ch);
            }

            // Flip SPE 0→1 so TDEF transitions and fires the SPTI event.
            //
            // CRITICAL: the SPTI / SPRI events (which AOS routes to the DMA TX /
            // RX trigger inputs) are ONLY generated when the corresponding
            // `CR1.TXIE` / `CR1.RXIE` interrupt-enable bits are set. This is
            // documented in the HC32F460 user manual and matches Zephyr's
            // `spi_hc32_dma_transceive` which does `LL_SPI_EnableIT_TXE` +
            // `LL_SPI_EnableIT_RXNE` before `LL_SPI_Enable`. The bits act
            // purely as event gates for the AOS bus here; the DMA TC
            // interrupt is what would normally drive our wakers (and
            // `wait_for_completion` also falls back to polling the INTSTAT1
            // TC flag directly).
            self.modify_reg(CR1_OFFSET, |v| v | CR1_TXIE | CR1_RXIE);
            self.flush_rx();
            self.clear_status();
            self.spi_enable();

            dma::wait_for_completion(tx_ch).await;
            dma::wait_for_completion(rx_ch).await;

            // Ensure the last byte actually left the shift register.
            self.wait_idle();

            let sr = self.read_reg(SR_OFFSET);
            self.spi_disable();
            // Disable the TXIE/RXIE gates now that the DMA cascade is done,
            // so they don't accidentally drive the NVIC if anyone later wires
            // the SPI IRQs up.
            self.modify_reg(CR1_OFFSET, |v| v & !(CR1_TXIE | CR1_RXIE));
            if sr & SR_OVRERF != 0 {
                self.clear_status();
                return Err(SpiError::Overrun);
            }

            done += chunk;
        }
        Ok(())
    }

    // ------------- Interrupt-mode transfer -------------

    async fn irq_transfer(&mut self, read: &mut [u8], write: &[u8]) -> Result<(), SpiError> {
        let len = read.len().max(write.len());
        if len == 0 {
            return Ok(());
        }

        SPI_ERR_FLAGS[T::index()].store(0, Ordering::Relaxed);

        self.spi_disable();
        self.flush_rx();
        self.clear_status();
        self.modify_reg(CR1_OFFSET, |v| v | CR1_EIE);
        self.spi_enable();

        for i in 0..len {
            self.irq_wait_tx_empty().await?;
            let tx = if i < write.len() { write[i] } else { 0xFF };
            self.write_reg(DR_OFFSET, tx as u32);

            self.irq_wait_rx_ready().await?;
            let rx = (self.read_reg(DR_OFFSET) & 0xFF) as u8;
            if i < read.len() {
                read[i] = rx;
            }
        }

        self.wait_idle();
        self.modify_reg(CR1_OFFSET, |v| v & !CR1_EIE);
        self.spi_disable();
        Ok(())
    }

    async fn irq_wait_tx_empty(&self) -> Result<(), SpiError> {
        poll_fn(|cx| {
            let sr = self.read_reg(SR_OFFSET);
            if sr & SR_TDEF != 0 {
                return Poll::Ready(Ok(()));
            }
            if let Some(e) = take_err(T::index()) {
                return Poll::Ready(Err(e));
            }
            SPI_TX_WAKERS[T::index()].register(cx.waker());
            let sr = self.read_reg(SR_OFFSET);
            if sr & SR_TDEF != 0 {
                return Poll::Ready(Ok(()));
            }
            self.modify_reg(CR1_OFFSET, |v| v | CR1_TXIE);
            Poll::Pending
        })
        .await
    }

    async fn irq_wait_rx_ready(&self) -> Result<(), SpiError> {
        poll_fn(|cx| {
            let sr = self.read_reg(SR_OFFSET);
            if sr & SR_RDFF != 0 {
                return Poll::Ready(Ok(()));
            }
            if let Some(e) = take_err(T::index()) {
                return Poll::Ready(Err(e));
            }
            SPI_RX_WAKERS[T::index()].register(cx.waker());
            let sr = self.read_reg(SR_OFFSET);
            if sr & SR_RDFF != 0 {
                return Poll::Ready(Ok(()));
            }
            self.modify_reg(CR1_OFFSET, |v| v | CR1_RXIE);
            Poll::Pending
        })
        .await
    }

    // ------------- High-level transaction (CS aware) -------------

    fn run_blocking_op(&mut self, op: &mut embedded_hal::spi::Operation<'_, u8>) {
        use embedded_hal::spi::Operation;
        match op {
            Operation::Read(buf) => self.raw_blocking_read(buf),
            Operation::Write(buf) => self.raw_blocking_write(buf),
            Operation::Transfer(rx, tx) => self.raw_blocking_transfer(rx, tx),
            Operation::TransferInPlace(buf) => self.raw_blocking_transfer_in_place(buf),
            Operation::DelayNs(ns) => {
                // Tight CPU spin — sufficient for the short delays SpiDevice
                // typically uses (chip-select hold, command spacing).
                let cycles = (*ns / 10).max(1);
                for _ in 0..cycles {
                    cortex_m::asm::nop();
                }
            }
        }
    }

    async fn run_async_op(&mut self, op: &mut embedded_hal::spi::Operation<'_, u8>) -> Result<(), SpiError> {
        use embedded_hal::spi::Operation;
        match op {
            Operation::Read(buf) => self.raw_async_read(buf).await,
            Operation::Write(buf) => self.raw_async_write(buf).await,
            Operation::Transfer(rx, tx) => self.raw_async_transfer(rx, tx).await,
            Operation::TransferInPlace(buf) => self.raw_async_transfer_in_place(buf).await,
            Operation::DelayNs(ns) => {
                // Use embassy_time::Timer when available, otherwise spin.
                embassy_time::Timer::after(embassy_time::Duration::from_nanos(*ns as u64)).await;
                Ok(())
            }
        }
    }
}

fn take_err(idx: usize) -> Option<SpiError> {
    let bits = SPI_ERR_FLAGS[idx].swap(0, Ordering::AcqRel);
    if bits == 0 {
        return None;
    }
    if bits & (SR_OVRERF as u8) != 0 {
        return Some(SpiError::Overrun);
    }
    if bits & (SR_MODFERF as u8) != 0 {
        return Some(SpiError::ModeFault);
    }
    if bits & (SR_PERF as u8) != 0 {
        return Some(SpiError::Parity);
    }
    if bits & (SR_UDRERF as u8) != 0 {
        return Some(SpiError::Underrun);
    }
    Some(SpiError::Bus)
}

// ---- ISR plumbing ------------------------------------------------------------

#[inline]
fn regs_read(base: u32, offset: usize) -> u32 {
    unsafe { core::ptr::read_volatile((base as usize + offset) as *const u32) }
}
#[inline]
fn regs_write(base: u32, offset: usize, val: u32) {
    unsafe { core::ptr::write_volatile((base as usize + offset) as *mut u32, val) }
}

fn on_tx_interrupt(base: u32, idx: usize) {
    let cr1 = regs_read(base, CR1_OFFSET);
    regs_write(base, CR1_OFFSET, cr1 & !CR1_TXIE);
    SPI_TX_WAKERS[idx].wake();
}

fn on_rx_interrupt(base: u32, idx: usize) {
    let cr1 = regs_read(base, CR1_OFFSET);
    regs_write(base, CR1_OFFSET, cr1 & !CR1_RXIE);
    SPI_RX_WAKERS[idx].wake();
}

fn on_err_interrupt(base: u32, idx: usize) {
    let sr = regs_read(base, SR_OFFSET);
    let err_bits = (sr & SR_ERR_MASK) as u8;
    if err_bits != 0 {
        SPI_ERR_FLAGS[idx].fetch_or(err_bits, Ordering::AcqRel);
        if sr & SR_OVRERF != 0 {
            let _ = regs_read(base, DR_OFFSET);
        }
        regs_write(base, SR_OFFSET, sr & !SR_ERR_MASK);
    }
    SPI_TX_WAKERS[idx].wake();
    SPI_RX_WAKERS[idx].wake();
    SPI_ERR_WAKERS[idx].wake();
}

pub struct TxInterruptHandler<T: Instance> {
    _phantom: PhantomData<T>,
}
pub struct RxInterruptHandler<T: Instance> {
    _phantom: PhantomData<T>,
}
pub struct ErrInterruptHandler<T: Instance> {
    _phantom: PhantomData<T>,
}

impl<T: Instance, I: crate::interrupt::typelevel::Interrupt> crate::interrupt::typelevel::Handler<I>
    for TxInterruptHandler<T>
{
    unsafe fn on_interrupt() {
        on_tx_interrupt(T::base_addr(), T::index());
    }
}
impl<T: Instance, I: crate::interrupt::typelevel::Interrupt> crate::interrupt::typelevel::Handler<I>
    for RxInterruptHandler<T>
{
    unsafe fn on_interrupt() {
        on_rx_interrupt(T::base_addr(), T::index());
    }
}
impl<T: Instance, I: crate::interrupt::typelevel::Interrupt> crate::interrupt::typelevel::Handler<I>
    for ErrInterruptHandler<T>
{
    unsafe fn on_interrupt() {
        on_err_interrupt(T::base_addr(), T::index());
    }
}

// ---- embedded-hal trait impls ------------------------------------------------

impl<T: Instance> embedded_hal::spi::ErrorType for Spi<'_, T> {
    type Error = SpiError;
}

/// Blocking [`SpiDevice`]. CS is asserted around the whole transaction; each
/// individual `Operation` runs without touching CS.
impl<T: Instance> embedded_hal::spi::SpiDevice<u8> for Spi<'_, T> {
    fn transaction(&mut self, operations: &mut [embedded_hal::spi::Operation<'_, u8>]) -> Result<(), Self::Error> {
        self.cs_assert();
        for op in operations.iter_mut() {
            self.run_blocking_op(op);
        }
        self.wait_idle();
        self.cs_deassert();
        Ok(())
    }
}

/// Async [`SpiDevice`]. Same CS framing as the blocking impl.
impl<T: Instance> embedded_hal_async::spi::SpiDevice<u8> for Spi<'_, T> {
    async fn transaction(
        &mut self,
        operations: &mut [embedded_hal::spi::Operation<'_, u8>],
    ) -> Result<(), Self::Error> {
        self.cs_assert();
        let mut result = Ok(());
        for op in operations.iter_mut() {
            if let Err(e) = self.run_async_op(op).await {
                result = Err(e);
                break;
            }
        }
        self.wait_idle();
        self.cs_deassert();
        result
    }
}
