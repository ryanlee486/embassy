use core::marker::PhantomData;

use embassy_hal_internal::{Peri, PeripheralType};

use crate::rcc;

const CTRL_OFFSET: usize = 0x00;
const SR_OFFSET: usize = 0x04;
const ER_OFFSET: usize = 0x08;
const CFGR_OFFSET: usize = 0x0C;
const TXBUF_OFFSET: usize = 0x10;
const RXBUF_OFFSET: usize = 0x14;
const PR_OFFSET: usize = 0x18;

// CTRL bits
const CTRL_TXE: u32 = 1 << 0;
const CTRL_RXE: u32 = 1 << 2;
const CTRL_WMS: u32 = 1 << 5;
const CTRL_MCKOE: u32 = 1 << 7;
const CTRL_FIFOR: u32 = 1 << 16;
const CTRL_SDOE: u32 = 1 << 19;
const CTRL_LRCKOE: u32 = 1 << 20;
const CTRL_CKOE: u32 = 1 << 21;

// SR bits
const SR_TXBE: u32 = 1 << 2;
const SR_TXBF: u32 = 1 << 3;
const SR_RXBE: u32 = 1 << 4;

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Standard {
    Philips = 0,
    Msb = 1,
    Lsb = 2,
    Pcm = 3,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum DataLength {
    Bits16 = 0,
    Bits24 = 1,
    Bits32 = 2,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum ChannelLength {
    Bits16 = 0,
    Bits32 = 1,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Mode {
    Master,
    Slave,
}

pub struct Config {
    pub standard: Standard,
    pub data_length: DataLength,
    pub channel_length: ChannelLength,
    pub mode: Mode,
    pub mck_output: bool,
    pub audio_div: u8,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            standard: Standard::Philips,
            data_length: DataLength::Bits16,
            channel_length: ChannelLength::Bits32,
            mode: Mode::Master,
            mck_output: false,
            audio_div: 8,
        }
    }
}

pub(crate) trait SealedInstance {
    fn base_addr() -> u32;
    fn fcg_bit() -> u32;
    fn tx_dma_source() -> u32;
    fn rx_dma_source() -> u32;
}

#[allow(private_bounds)]
pub trait Instance: SealedInstance + PeripheralType + 'static {}

macro_rules! impl_i2s {
    ($name:ident, $base:expr, $fcg_bit:expr, $tx_src:expr, $rx_src:expr) => {
        impl SealedInstance for crate::chips::hc32f460::peripherals::$name {
            fn base_addr() -> u32 {
                $base
            }
            fn fcg_bit() -> u32 {
                $fcg_bit
            }
            fn tx_dma_source() -> u32 {
                $tx_src
            }
            fn rx_dma_source() -> u32 {
                $rx_src
            }
        }
        impl Instance for crate::chips::hc32f460::peripherals::$name {}
    };
}

// I2S1-4 are on FCG1, bits 12-15.
// DMA trigger sources: only I2S3 TX is defined in interrupt_source;
// use placeholder 0 for others (user must configure AOS manually).
use crate::pac::interrupt_source;

impl_i2s!(I2S1, 0x4001_E000, 12, 0, 0);
impl_i2s!(I2S2, 0x4001_E400, 13, 0, 0);
impl_i2s!(I2S3, 0x4002_2000, 14, interrupt_source::I2S3_TXIRQOUT, 0);
impl_i2s!(I2S4, 0x4002_2400, 15, 0, 0);

pub struct I2s<'d, T: Instance> {
    _phantom: PhantomData<&'d mut T>,
    base: u32,
}

impl<'d, T: Instance> I2s<'d, T> {
    pub fn new(_i2s: Peri<'d, T>, config: Config) -> Self {
        let base = T::base_addr();

        rcc::enable_peripheral(1, 1 << T::fcg_bit());

        let i2s = Self {
            _phantom: PhantomData,
            base,
        };

        // Reset FIFO
        i2s.modify_ctrl(|v| v | CTRL_FIFOR);

        // Configure CFGR: standard, data length, channel length
        let cfgr =
            (config.standard as u32) | ((config.data_length as u32) << 2) | ((config.channel_length as u32) << 4);
        i2s.write_reg(CFGR_OFFSET, cfgr);

        // Configure prescaler
        i2s.write_reg(PR_OFFSET, config.audio_div as u32);

        // Clear errors
        i2s.write_reg(ER_OFFSET, 0);

        // Build CTRL: master/slave, MCK output, pin output enables
        let mut ctrl = CTRL_SDOE | CTRL_LRCKOE | CTRL_CKOE;
        if config.mode == Mode::Slave {
            ctrl |= CTRL_WMS;
        }
        if config.mck_output {
            ctrl |= CTRL_MCKOE;
        }
        i2s.write_reg(CTRL_OFFSET, ctrl);

        i2s
    }

    pub fn enable_tx(&self) {
        self.modify_ctrl(|v| v | CTRL_TXE);
    }

    pub fn enable_rx(&self) {
        self.modify_ctrl(|v| v | CTRL_RXE);
    }

    pub fn disable_tx(&self) {
        self.modify_ctrl(|v| v & !CTRL_TXE);
    }

    pub fn disable_rx(&self) {
        self.modify_ctrl(|v| v & !CTRL_RXE);
    }

    pub fn blocking_write(&self, data: &[u32]) {
        self.enable_tx();
        for &sample in data {
            while self.read_reg(SR_OFFSET) & SR_TXBF != 0 {}
            self.write_reg(TXBUF_OFFSET, sample);
        }
        self.disable_tx();
    }

    pub fn blocking_read(&self, data: &mut [u32]) {
        self.enable_rx();
        for sample in data.iter_mut() {
            while self.read_reg(SR_OFFSET) & SR_RXBE != 0 {}
            *sample = self.read_reg(RXBUF_OFFSET);
        }
        self.disable_rx();
    }

    pub fn write_sample(&self, sample: u32) {
        while self.read_reg(SR_OFFSET) & SR_TXBF != 0 {}
        self.write_reg(TXBUF_OFFSET, sample);
    }

    pub fn read_sample(&self) -> u32 {
        while self.read_reg(SR_OFFSET) & SR_RXBE != 0 {}
        self.read_reg(RXBUF_OFFSET)
    }

    pub fn tx_buffer_empty(&self) -> bool {
        self.read_reg(SR_OFFSET) & SR_TXBE != 0
    }

    pub fn tx_dma_source() -> u32 {
        T::tx_dma_source()
    }

    pub fn rx_dma_source() -> u32 {
        T::rx_dma_source()
    }

    pub fn txbuf_addr(&self) -> u32 {
        self.base + TXBUF_OFFSET as u32
    }

    pub fn rxbuf_addr(&self) -> u32 {
        self.base + RXBUF_OFFSET as u32
    }

    fn modify_ctrl(&self, f: impl FnOnce(u32) -> u32) {
        let v = self.read_reg(CTRL_OFFSET);
        self.write_reg(CTRL_OFFSET, f(v));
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
