use core::marker::PhantomData;

use embassy_hal_internal::{Peri, PeripheralType};

use crate::gpio::{self, GpioPin, Mode, OutputType, Pull};
use crate::rcc;

const CR1_OFFSET: usize = 0x00;
const SR_OFFSET: usize = 0x1C;
const CLR_OFFSET: usize = 0x20;
const DTR_OFFSET: usize = 0x24;
const DRR_OFFSET: usize = 0x28;
const CCR_OFFSET: usize = 0x2C;
const FLTR_OFFSET: usize = 0x30;

// CR1 bits
const CR1_PE: u32 = 1 << 0;
const CR1_RESTART: u32 = 1 << 7;
const CR1_START: u32 = 1 << 8;
const CR1_STOP: u32 = 1 << 9;
const CR1_ACK: u32 = 1 << 10;
const CR1_SWRST: u32 = 1 << 15;

// SR bits
const SR_STARTF: u32 = 1 << 0;
const SR_TENDF: u32 = 1 << 3;
const SR_STOPF: u32 = 1 << 4;
const SR_RFULLF: u32 = 1 << 6;
const SR_ARLOF: u32 = 1 << 9;
const SR_NACKF: u32 = 1 << 12;

// CLR bits (same positions as SR)
const CLR_STARTFCLR: u32 = 1 << 0;
const CLR_TENDFCLR: u32 = 1 << 3;
const CLR_STOPFCLR: u32 = 1 << 4;
const CLR_RFULLFCLR: u32 = 1 << 6;
const CLR_ARLOFCLR: u32 = 1 << 9;
const CLR_NACKFCLR: u32 = 1 << 12;

// FLTR: enable analog noise filter
const FLTR_ANFEN: u32 = 1 << 5;

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Speed {
    Standard100k,
    Fast400k,
}

pub struct Config {
    pub speed: Speed,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            speed: Speed::Standard100k,
        }
    }
}

#[derive(Debug)]
pub enum I2cError {
    Nack,
    Bus,
    Arbitration,
}

impl embedded_hal::i2c::Error for I2cError {
    fn kind(&self) -> embedded_hal::i2c::ErrorKind {
        match self {
            I2cError::Nack => embedded_hal::i2c::ErrorKind::NoAcknowledge(
                embedded_hal::i2c::NoAcknowledgeSource::Unknown,
            ),
            I2cError::Bus => embedded_hal::i2c::ErrorKind::Bus,
            I2cError::Arbitration => embedded_hal::i2c::ErrorKind::ArbitrationLoss,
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

macro_rules! impl_i2c {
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

impl_i2c!(I2C1, 0x4004_E000, 1, 20);
impl_i2c!(I2C3, 0x4004_E800, 1, 22);

pub struct I2c<'d, T: Instance> {
    _phantom: PhantomData<&'d mut T>,
    base: u32,
}

/// Compute the CCR register value for the desired I2C clock speed.
///
/// The SCL frequency is: PCLK3 / ((SLOWW + 1 + SHIGHW + 1) * 2^FREQ).
fn compute_ccr(pclk3: u32, target_freq: u32) -> u32 {
    let total = pclk3 / target_freq;
    let mut freq_div: u32 = 0;
    while freq_div < 7 {
        let periods = total >> freq_div;
        if periods <= 64 {
            break;
        }
        freq_div += 1;
    }
    let periods = (total >> freq_div).max(2).min(64);
    let half = periods / 2;
    let other = periods - half;
    let sloww = half.saturating_sub(1).min(31);
    let shighw = other.saturating_sub(1).min(31);
    sloww | (shighw << 8) | (freq_div << 16)
}

impl<'d, T: Instance> I2c<'d, T> {
    pub fn new(
        _i2c: Peri<'d, T>,
        sda_pin: Peri<'_, impl GpioPin>,
        scl_pin: Peri<'_, impl GpioPin>,
        sda_af: u8,
        scl_af: u8,
        config: Config,
    ) -> Self {
        let base = T::base_addr();

        rcc::enable_peripheral(T::fcg_reg(), 1 << T::fcg_bit());

        gpio::configure_pin(
            scl_pin.port(),
            scl_pin.pin(),
            Mode::Alternate(scl_af),
            Pull::Up,
            OutputType::OpenDrain,
        );
        gpio::configure_pin(
            sda_pin.port(),
            sda_pin.pin(),
            Mode::Alternate(sda_af),
            Pull::Up,
            OutputType::OpenDrain,
        );

        let i2c = Self {
            _phantom: PhantomData,
            base,
        };

        // Software reset then disable
        i2c.write_reg(CR1_OFFSET, CR1_SWRST);
        i2c.write_reg(CR1_OFFSET, 0);

        let target = match config.speed {
            Speed::Standard100k => 100_000,
            Speed::Fast400k => 400_000,
        };
        i2c.write_reg(CCR_OFFSET, compute_ccr(rcc::pclk3_freq(), target));

        // Enable analog noise filter
        i2c.write_reg(FLTR_OFFSET, FLTR_ANFEN);

        // Enable: PE + RESTART + ACK
        i2c.write_reg(CR1_OFFSET, CR1_PE | CR1_RESTART | CR1_ACK);

        i2c
    }

    fn check_errors(&self) -> Result<(), I2cError> {
        let sr = self.read_reg(SR_OFFSET);
        if sr & SR_ARLOF != 0 {
            self.write_reg(CLR_OFFSET, CLR_ARLOFCLR);
            return Err(I2cError::Arbitration);
        }
        if sr & SR_NACKF != 0 {
            self.write_reg(CLR_OFFSET, CLR_NACKFCLR);
            return Err(I2cError::Nack);
        }
        Ok(())
    }

    fn generate_start(&self) -> Result<(), I2cError> {
        self.modify_cr1(|v| v | CR1_START);
        let mut timeout = 100_000u32;
        while self.read_reg(SR_OFFSET) & SR_STARTF == 0 {
            self.check_errors()?;
            timeout -= 1;
            if timeout == 0 {
                return Err(I2cError::Bus);
            }
        }
        self.write_reg(CLR_OFFSET, CLR_STARTFCLR);
        Ok(())
    }

    fn send_address(&self, addr: u8, read: bool) -> Result<(), I2cError> {
        let byte = (addr << 1) | if read { 1 } else { 0 };
        self.write_dtr(byte);
        let mut timeout = 100_000u32;
        while self.read_reg(SR_OFFSET) & SR_TENDF == 0 {
            self.check_errors()?;
            timeout -= 1;
            if timeout == 0 {
                return Err(I2cError::Bus);
            }
        }
        self.check_errors()?;
        self.write_reg(CLR_OFFSET, CLR_TENDFCLR);
        Ok(())
    }

    fn send_byte(&self, byte: u8) -> Result<(), I2cError> {
        self.write_dtr(byte);
        let mut timeout = 100_000u32;
        while self.read_reg(SR_OFFSET) & SR_TENDF == 0 {
            self.check_errors()?;
            timeout -= 1;
            if timeout == 0 {
                return Err(I2cError::Bus);
            }
        }
        self.check_errors()?;
        self.write_reg(CLR_OFFSET, CLR_TENDFCLR);
        Ok(())
    }

    fn recv_byte(&self, ack: bool) -> Result<u8, I2cError> {
        if !ack {
            self.modify_cr1(|v| v & !CR1_ACK);
        }
        let mut timeout = 100_000u32;
        while self.read_reg(SR_OFFSET) & SR_RFULLF == 0 {
            self.check_errors()?;
            timeout -= 1;
            if timeout == 0 {
                return Err(I2cError::Bus);
            }
        }
        let byte = self.read_drr();
        self.write_reg(CLR_OFFSET, CLR_RFULLFCLR);
        if !ack {
            self.modify_cr1(|v| v | CR1_ACK);
        }
        Ok(byte)
    }

    fn generate_stop(&self) -> Result<(), I2cError> {
        self.modify_cr1(|v| v | CR1_STOP);
        let mut timeout = 100_000u32;
        while self.read_reg(SR_OFFSET) & SR_STOPF == 0 {
            timeout -= 1;
            if timeout == 0 {
                return Err(I2cError::Bus);
            }
        }
        self.write_reg(CLR_OFFSET, CLR_STOPFCLR);
        Ok(())
    }

    pub fn blocking_write(&mut self, addr: u8, data: &[u8]) -> Result<(), I2cError> {
        self.generate_start()?;
        self.send_address(addr, false)?;
        for &byte in data {
            self.send_byte(byte)?;
        }
        self.generate_stop()
    }

    pub fn blocking_read(&mut self, addr: u8, data: &mut [u8]) -> Result<(), I2cError> {
        let len = data.len();
        self.generate_start()?;
        self.send_address(addr, true)?;
        for (i, byte) in data.iter_mut().enumerate() {
            let last = i == len - 1;
            *byte = self.recv_byte(!last)?;
        }
        self.generate_stop()
    }

    pub fn blocking_write_read(
        &mut self,
        addr: u8,
        write_data: &[u8],
        read_data: &mut [u8],
    ) -> Result<(), I2cError> {
        self.generate_start()?;
        self.send_address(addr, false)?;
        for &byte in write_data {
            self.send_byte(byte)?;
        }
        // Repeated start
        let read_len = read_data.len();
        self.generate_start()?;
        self.send_address(addr, true)?;
        for (i, byte) in read_data.iter_mut().enumerate() {
            let last = i == read_len - 1;
            *byte = self.recv_byte(!last)?;
        }
        self.generate_stop()
    }

    fn modify_cr1(&self, f: impl FnOnce(u32) -> u32) {
        let val = self.read_reg(CR1_OFFSET);
        self.write_reg(CR1_OFFSET, f(val));
    }

    #[inline(always)]
    fn read_reg(&self, offset: usize) -> u32 {
        unsafe { core::ptr::read_volatile((self.base as usize + offset) as *const u32) }
    }

    #[inline(always)]
    fn write_reg(&self, offset: usize, val: u32) {
        unsafe { core::ptr::write_volatile((self.base as usize + offset) as *mut u32, val) }
    }

    #[inline(always)]
    fn write_dtr(&self, val: u8) {
        unsafe { core::ptr::write_volatile((self.base as usize + DTR_OFFSET) as *mut u8, val) }
    }

    #[inline(always)]
    fn read_drr(&self) -> u8 {
        unsafe { core::ptr::read_volatile((self.base as usize + DRR_OFFSET) as *const u8) }
    }
}

impl<T: Instance> embedded_hal::i2c::ErrorType for I2c<'_, T> {
    type Error = I2cError;
}

impl<T: Instance> embedded_hal::i2c::I2c for I2c<'_, T> {
    fn transaction(
        &mut self,
        address: u8,
        operations: &mut [embedded_hal::i2c::Operation<'_>],
    ) -> Result<(), Self::Error> {
        let op_count = operations.len();
        if op_count == 0 {
            return Ok(());
        }

        for (i, op) in operations.iter_mut().enumerate() {
            self.generate_start()?;
            let is_last_op = i == op_count - 1;

            match op {
                embedded_hal::i2c::Operation::Write(data) => {
                    self.send_address(address, false)?;
                    for &byte in data.iter() {
                        self.send_byte(byte)?;
                    }
                }
                embedded_hal::i2c::Operation::Read(data) => {
                    let read_len = data.len();
                    self.send_address(address, true)?;
                    for (j, byte) in data.iter_mut().enumerate() {
                        let last_byte = j == read_len - 1;
                        let send_ack = !(last_byte && is_last_op);
                        *byte = self.recv_byte(send_ack)?;
                    }
                }
            }
        }

        self.generate_stop()
    }
}
