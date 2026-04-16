use core::marker::PhantomData;

use embassy_hal_internal::{Peri, PeripheralType};

use crate::gpio::{self, GpioPin, Mode, OutputType, Pull};
use crate::rcc;

const DR_OFFSET: usize = 0x00;
const CR1_OFFSET: usize = 0x04;
const SR_OFFSET: usize = 0x14;
const CFG2_OFFSET: usize = 0x18;

const CR1_MSTR: u32 = 1 << 3;
const CR1_SPE: u32 = 1 << 6;

const SR_OVRERF: u32 = 1 << 0;
const SR_IDLNF: u32 = 1 << 1;
const SR_TDEF: u32 = 1 << 5;
const SR_RDFF: u32 = 1 << 7;

const CFG2_CPHA: u32 = 1 << 0;
const CFG2_CPOL: u32 = 1 << 1;
const CFG2_LSBF: u32 = 1 << 12;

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

pub(crate) trait SealedInstance {
    fn base_addr() -> u32;
    fn fcg_reg() -> u32;
    fn fcg_bit() -> u32;
}

#[allow(private_bounds)]
pub trait Instance: SealedInstance + PeripheralType + 'static {}

macro_rules! impl_spi {
    ($name:ident, $base:expr, $fcg_reg:expr, $fcg_bit:expr) => {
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
        }
        impl Instance for crate::chips::hc32f460::peripherals::$name {}
    };
}

impl_spi!(SPI1, 0x4001_C000, 1, 16);
impl_spi!(SPI3, 0x4002_0000, 1, 18);

pub struct Spi<'d, T: Instance> {
    _phantom: PhantomData<&'d mut T>,
    base: u32,
}

/// Compute the MBR prescaler value for the desired SPI clock frequency.
/// MBR divides PCLK1 by 2^(MBR+1): 0 → /2, 1 → /4, … 7 → /256.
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
    pub fn new(
        _spi: Peri<'d, T>,
        sck_pin: Peri<'_, impl GpioPin>,
        mosi_pin: Peri<'_, impl GpioPin>,
        miso_pin: Peri<'_, impl GpioPin>,
        sck_af: u8,
        mosi_af: u8,
        miso_af: u8,
        config: Config,
    ) -> Self {
        let base = T::base_addr();

        rcc::enable_peripheral(T::fcg_reg(), 1 << T::fcg_bit());

        gpio::configure_pin(
            sck_pin.port(),
            sck_pin.pin(),
            Mode::Alternate(sck_af),
            Pull::None,
            OutputType::PushPull,
        );
        gpio::configure_pin(
            mosi_pin.port(),
            mosi_pin.pin(),
            Mode::Alternate(mosi_af),
            Pull::None,
            OutputType::PushPull,
        );
        gpio::configure_pin(
            miso_pin.port(),
            miso_pin.pin(),
            Mode::Alternate(miso_af),
            Pull::Up,
            OutputType::PushPull,
        );

        let spi = Self {
            _phantom: PhantomData,
            base,
        };

        spi.write_reg(CR1_OFFSET, 0);

        let mbr = compute_mbr(rcc::pclk1_freq(), config.frequency);
        let mut cfg2: u32 = 0;
        if config.clock_phase == ClockPhase::CaptureOnSecondEdge {
            cfg2 |= CFG2_CPHA;
        }
        if config.clock_polarity == ClockPolarity::IdleHigh {
            cfg2 |= CFG2_CPOL;
        }
        cfg2 |= (mbr as u32 & 0x7) << 2;
        cfg2 |= 0x7 << 8; // DSIZE = 7 → 8-bit frames
        if config.bit_order == BitOrder::LsbFirst {
            cfg2 |= CFG2_LSBF;
        }
        spi.write_reg(CFG2_OFFSET, cfg2);

        spi.write_reg(CR1_OFFSET, CR1_MSTR | CR1_SPE);

        spi
    }

    fn flush_rx(&self) {
        while self.read_reg(SR_OFFSET) & SR_RDFF != 0 {
            let _ = self.read_reg(DR_OFFSET);
        }
    }

    fn clear_errors(&self) {
        let sr = self.read_reg(SR_OFFSET);
        if sr & SR_OVRERF != 0 {
            let _ = self.read_reg(DR_OFFSET);
            self.write_reg(SR_OFFSET, sr & !SR_OVRERF);
        }
    }

    pub fn blocking_transfer(&mut self, read: &mut [u8], write: &[u8]) {
        self.clear_errors();
        self.flush_rx();

        let len = read.len().max(write.len());
        for i in 0..len {
            let tx = if i < write.len() { write[i] } else { 0x00 };
            while self.read_reg(SR_OFFSET) & SR_TDEF == 0 {}
            self.write_reg(DR_OFFSET, tx as u32);
            while self.read_reg(SR_OFFSET) & SR_RDFF == 0 {}
            let rx = (self.read_reg(DR_OFFSET) & 0xFF) as u8;
            if i < read.len() {
                read[i] = rx;
            }
        }
    }

    pub fn blocking_write(&mut self, data: &[u8]) {
        self.clear_errors();
        self.flush_rx();
        for &byte in data {
            while self.read_reg(SR_OFFSET) & SR_TDEF == 0 {}
            self.write_reg(DR_OFFSET, byte as u32);
            while self.read_reg(SR_OFFSET) & SR_RDFF == 0 {}
            let _ = self.read_reg(DR_OFFSET);
        }
    }

    pub fn blocking_read(&mut self, data: &mut [u8]) {
        self.clear_errors();
        self.flush_rx();
        for byte in data.iter_mut() {
            while self.read_reg(SR_OFFSET) & SR_TDEF == 0 {}
            self.write_reg(DR_OFFSET, 0x00);
            while self.read_reg(SR_OFFSET) & SR_RDFF == 0 {}
            *byte = (self.read_reg(DR_OFFSET) & 0xFF) as u8;
        }
    }

    pub fn blocking_transfer_in_place(&mut self, data: &mut [u8]) {
        self.clear_errors();
        self.flush_rx();
        for byte in data.iter_mut() {
            while self.read_reg(SR_OFFSET) & SR_TDEF == 0 {}
            self.write_reg(DR_OFFSET, *byte as u32);
            while self.read_reg(SR_OFFSET) & SR_RDFF == 0 {}
            *byte = (self.read_reg(DR_OFFSET) & 0xFF) as u8;
        }
    }

    pub fn blocking_flush(&mut self) {
        while self.read_reg(SR_OFFSET) & SR_IDLNF != 0 {}
    }

    #[inline(always)]
    fn read_reg(&self, offset: usize) -> u32 {
        unsafe { core::ptr::read_volatile((self.base as usize + offset) as *const u32) }
    }

    #[inline(always)]
    fn write_reg(&self, offset: usize, val: u32) {
        unsafe { core::ptr::write_volatile((self.base as usize + offset) as *mut u32, val) }
    }
}

impl<T: Instance> embedded_hal::spi::ErrorType for Spi<'_, T> {
    type Error = core::convert::Infallible;
}

impl<T: Instance> embedded_hal::spi::SpiBus<u8> for Spi<'_, T> {
    fn read(&mut self, words: &mut [u8]) -> Result<(), Self::Error> {
        self.blocking_read(words);
        Ok(())
    }

    fn write(&mut self, words: &[u8]) -> Result<(), Self::Error> {
        self.blocking_write(words);
        Ok(())
    }

    fn transfer(&mut self, read: &mut [u8], write: &[u8]) -> Result<(), Self::Error> {
        self.blocking_transfer(read, write);
        Ok(())
    }

    fn transfer_in_place(&mut self, words: &mut [u8]) -> Result<(), Self::Error> {
        self.blocking_transfer_in_place(words);
        Ok(())
    }

    fn flush(&mut self) -> Result<(), Self::Error> {
        self.blocking_flush();
        Ok(())
    }
}
