use core::marker::PhantomData;

use embassy_hal_internal::{Peri, PeripheralType};

use crate::gpio::{self, GpioPin, Mode, OutputType, Pull};
use crate::rcc;

pub mod buffered;

// Register offsets within the USART peripheral block
pub(crate) const SR_OFFSET: usize = 0x00;
pub(crate) const DR_OFFSET: usize = 0x04;
const BRR_OFFSET: usize = 0x08;
pub(crate) const CR1_OFFSET: usize = 0x0C;
const CR2_OFFSET: usize = 0x10;
const PR_OFFSET: usize = 0x18;

// SR flags
const SR_RXNE: u32 = 1 << 5;
const SR_TC: u32 = 1 << 6;
const SR_TXE: u32 = 1 << 7;

// CR1 bits
const CR1_RE: u32 = 1 << 2;
const CR1_TE: u32 = 1 << 3;
const CR1_PS: u32 = 1 << 9;
const CR1_PCE: u32 = 1 << 10;

// CR2 bits
const CR2_STOP: u32 = 1 << 13;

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
    fn ri_source() -> u32;
    fn ti_source() -> u32;
}

#[allow(private_bounds)]
pub trait Instance: SealedInstance + PeripheralType + 'static {}

macro_rules! impl_usart {
    ($name:ident, $base:expr, $fcg_reg:expr, $fcg_bit:expr, $idx:expr, $ri:expr, $ti:expr) => {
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
            fn ri_source() -> u32 {
                $ri
            }
            fn ti_source() -> u32 {
                $ti
            }
        }
        impl Instance for crate::chips::hc32f460::peripherals::$name {}
    };
}

use crate::pac::interrupt_source;

impl_usart!(
    USART1,
    0x4001_D000,
    1,
    24,
    0,
    interrupt_source::USART1_RI,
    interrupt_source::USART1_TI
);
impl_usart!(
    USART2,
    0x4001_D400,
    1,
    25,
    1,
    interrupt_source::USART2_RI,
    interrupt_source::USART2_TI
);
impl_usart!(
    USART3,
    0x4002_1000,
    1,
    26,
    2,
    interrupt_source::USART3_RI,
    interrupt_source::USART3_TI
);
impl_usart!(
    USART4,
    0x4002_1400,
    1,
    27,
    3,
    interrupt_source::USART4_RI,
    interrupt_source::USART4_TI
);

pub struct Uart<'d, T: Instance> {
    _phantom: PhantomData<&'d mut T>,
    base: u32,
}

impl<'d, T: Instance> Uart<'d, T> {
    pub fn new(
        _usart: Peri<'d, T>,
        tx_pin: Peri<'_, impl GpioPin>,
        rx_pin: Peri<'_, impl GpioPin>,
        tx_af: u8,
        rx_af: u8,
        config: Config,
    ) -> Self {
        let base = T::base_addr();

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
            Pull::Up,
            OutputType::PushPull,
        );

        let uart = Self {
            _phantom: PhantomData,
            base,
        };

        // Prescaler = 0 → divide-by-1
        uart.write_reg(PR_OFFSET, 0);

        uart.set_baudrate(config.baudrate);

        let cr2 = match config.stop_bits {
            StopBits::One => 0,
            StopBits::Two => CR2_STOP,
        };
        uart.write_reg(CR2_OFFSET, cr2);

        let mut cr1 = CR1_TE | CR1_RE;
        match config.parity {
            Parity::None => {}
            Parity::Even => cr1 |= CR1_PCE,
            Parity::Odd => cr1 |= CR1_PCE | CR1_PS,
        }
        uart.write_reg(CR1_OFFSET, cr1);

        uart
    }

    fn set_baudrate(&self, baudrate: u32) {
        let pclk1 = rcc::pclk1_freq();
        // Oversample x16 (OVER8=0): integer divisor = pclk / (baud * 16)
        let div_i = pclk1 / (baudrate * 16);
        // BRR: DIV_INTEGER[15:8] | DIV_FRACTION[6:0]
        let brr = (div_i.saturating_sub(1) << 8) | 0x7F;
        self.write_reg(BRR_OFFSET, brr);
    }

    pub fn blocking_write_byte(&mut self, byte: u8) {
        while self.read_reg(SR_OFFSET) & SR_TXE == 0 {}
        self.write_reg(DR_OFFSET, byte as u32);
    }

    pub fn blocking_read_byte(&mut self) -> u8 {
        while self.read_reg(SR_OFFSET) & SR_RXNE == 0 {}
        ((self.read_reg(DR_OFFSET) >> 16) & 0xFF) as u8
    }

    pub fn blocking_write(&mut self, buf: &[u8]) {
        for &byte in buf {
            self.blocking_write_byte(byte);
        }
        while self.read_reg(SR_OFFSET) & SR_TC == 0 {}
    }

    pub fn blocking_read(&mut self, buf: &mut [u8]) {
        for byte in buf.iter_mut() {
            *byte = self.blocking_read_byte();
        }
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

impl<T: Instance> embedded_io::ErrorType for Uart<'_, T> {
    type Error = core::convert::Infallible;
}

impl<T: Instance> embedded_io::Write for Uart<'_, T> {
    fn write(&mut self, buf: &[u8]) -> Result<usize, Self::Error> {
        self.blocking_write(buf);
        Ok(buf.len())
    }

    fn flush(&mut self) -> Result<(), Self::Error> {
        while self.read_reg(SR_OFFSET) & SR_TC == 0 {}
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

/// Wire USART RX/TX interrupts to NVIC lines via INTC for async operation.
///
/// `ri_irq` and `ti_irq` are the dedicated NVIC IRQ line numbers (0..127) to use.
pub fn enable_async<T: Instance>(ri_irq: u16, ti_irq: u16) {
    unsafe {
        crate::intc::irq_register(ri_irq, T::ri_source());
        crate::intc::irq_register(ti_irq, T::ti_source());
    }
    buffered::enable_rx_interrupt(T::base_addr());
}
