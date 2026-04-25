use core::future::poll_fn;
use core::marker::PhantomData;
use core::task::Poll;

use embassy_hal_internal::{Peri, PeripheralType};
use embassy_sync::waitqueue::AtomicWaker;

use crate::gpio::{self, GpioPin, Mode, OutputType, Pull};
use crate::pac::i2c1::RegisterBlock;
use crate::pac::interrupt_source;
use crate::rcc;

pub struct Config {
    /// I2C bus frequency in Hz.
    pub frequency_hz: u32,
}

impl Default for Config {
    fn default() -> Self {
        Self { frequency_hz: 100_000 }
    }
}

#[derive(Debug, Clone, Copy)]
pub enum I2cError {
    Nack,
    Bus,
    Arbitration,
    InvalidSpeed,
}

impl embedded_hal::i2c::Error for I2cError {
    fn kind(&self) -> embedded_hal::i2c::ErrorKind {
        match self {
            I2cError::Nack => {
                embedded_hal::i2c::ErrorKind::NoAcknowledge(embedded_hal::i2c::NoAcknowledgeSource::Unknown)
            }
            I2cError::Bus => embedded_hal::i2c::ErrorKind::Bus,
            I2cError::Arbitration => embedded_hal::i2c::ErrorKind::ArbitrationLoss,
            I2cError::InvalidSpeed => embedded_hal::i2c::ErrorKind::Other,
        }
    }
}

pub(crate) trait SealedInstance {
    fn base_addr() -> u32;
    fn fcg_reg() -> u32;
    fn fcg_bit() -> u32;
    fn index() -> usize;
    fn rxi_source() -> u32;
    fn txi_source() -> u32;
    fn tei_source() -> u32;
    fn eei_source() -> u32;
    fn rxi_irq() -> u16;
    fn txi_irq() -> u16;
    fn tei_irq() -> u16;
    fn eei_irq() -> u16;
}

#[allow(private_bounds)]
pub trait Instance: SealedInstance + PeripheralType + 'static {}

/// Type-safe SDA pin trait. Carries the alternate-function number.
pub trait SdaPin<T: Instance>: GpioPin {
    fn af() -> u8;
}

/// Type-safe SCL pin trait.
pub trait SclPin<T: Instance>: GpioPin {
    fn af() -> u8;
}

macro_rules! impl_i2c {
    ($name:ident, $base:expr, $fcg_reg:expr, $fcg_bit:expr, $idx:expr,
     $rxi:expr, $txi:expr, $tei:expr, $eei:expr,
     $rxi_irq:expr, $txi_irq:expr, $tei_irq:expr, $eei_irq:expr) => {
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
            fn rxi_source() -> u32 {
                $rxi
            }
            fn txi_source() -> u32 {
                $txi
            }
            fn tei_source() -> u32 {
                $tei
            }
            fn eei_source() -> u32 {
                $eei
            }
            fn rxi_irq() -> u16 {
                $rxi_irq
            }
            fn txi_irq() -> u16 {
                $txi_irq
            }
            fn tei_irq() -> u16 {
                $tei_irq
            }
            fn eei_irq() -> u16 {
                $eei_irq
            }
        }
        impl Instance for crate::chips::hc32f460::peripherals::$name {}
    };
}

macro_rules! impl_i2c_pin {
    (sda, $pin:ident, $i2c:ident, $af:expr) => {
        impl SdaPin<crate::chips::hc32f460::peripherals::$i2c> for crate::chips::hc32f460::peripherals::$pin {
            fn af() -> u8 {
                $af
            }
        }
    };
    (scl, $pin:ident, $i2c:ident, $af:expr) => {
        impl SclPin<crate::chips::hc32f460::peripherals::$i2c> for crate::chips::hc32f460::peripherals::$pin {
            fn af() -> u8 {
                $af
            }
        }
    };
}

// Peripheral instances with dedicated INTC IRQ assignments
impl_i2c!(
    I2C1,
    0x4004_E000,
    1,
    4,
    0,
    interrupt_source::I2C1_RXI,
    interrupt_source::I2C1_TXI,
    interrupt_source::I2C1_TEI,
    interrupt_source::I2C1_EEI,
    20,
    21,
    22,
    23
);
impl_i2c!(
    I2C3,
    0x4004_E800,
    1,
    6,
    1,
    interrupt_source::I2C3_RXI,
    interrupt_source::I2C3_TXI,
    interrupt_source::I2C3_TEI,
    interrupt_source::I2C3_EEI,
    26,
    27,
    28,
    29
);

// Pin-AF mappings from HC32F460 datasheet / pinctrl DTS
impl_i2c_pin!(scl, PC4, I2C1, 49);
impl_i2c_pin!(scl, PC0, I2C1, 49);
impl_i2c_pin!(scl, PA15, I2C1, 49);
impl_i2c_pin!(sda, PC5, I2C1, 48);
impl_i2c_pin!(sda, PC1, I2C1, 48);
impl_i2c_pin!(sda, PC10, I2C1, 48);
impl_i2c_pin!(scl, PB8, I2C3, 49);
impl_i2c_pin!(scl, PE15, I2C3, 49);
impl_i2c_pin!(sda, PB9, I2C3, 48);
impl_i2c_pin!(sda, PB10, I2C3, 48);

static I2C_WAKERS: [AtomicWaker; 2] = [const { AtomicWaker::new() }; 2];

fn on_i2c_interrupt(base: u32, index: usize) {
    let r = regs_from_base(base);
    r.cr2().write(|w| unsafe { w.bits(0) });
    I2C_WAKERS[index].wake();
}

fn regs_from_base(base: u32) -> &'static RegisterBlock {
    unsafe { &*(base as *const RegisterBlock) }
}

// ---- Interrupt handler types ----

pub struct RxInterruptHandler<T: Instance> {
    _phantom: PhantomData<T>,
}
pub struct TxInterruptHandler<T: Instance> {
    _phantom: PhantomData<T>,
}
pub struct TeiInterruptHandler<T: Instance> {
    _phantom: PhantomData<T>,
}
pub struct EeiInterruptHandler<T: Instance> {
    _phantom: PhantomData<T>,
}

impl<T: Instance, I: crate::interrupt::typelevel::Interrupt> crate::interrupt::typelevel::Handler<I>
    for RxInterruptHandler<T>
{
    unsafe fn on_interrupt() {
        on_i2c_interrupt(T::base_addr(), T::index());
    }
}
impl<T: Instance, I: crate::interrupt::typelevel::Interrupt> crate::interrupt::typelevel::Handler<I>
    for TxInterruptHandler<T>
{
    unsafe fn on_interrupt() {
        on_i2c_interrupt(T::base_addr(), T::index());
    }
}
impl<T: Instance, I: crate::interrupt::typelevel::Interrupt> crate::interrupt::typelevel::Handler<I>
    for TeiInterruptHandler<T>
{
    unsafe fn on_interrupt() {
        on_i2c_interrupt(T::base_addr(), T::index());
    }
}
impl<T: Instance, I: crate::interrupt::typelevel::Interrupt> crate::interrupt::typelevel::Handler<I>
    for EeiInterruptHandler<T>
{
    unsafe fn on_interrupt() {
        on_i2c_interrupt(T::base_addr(), T::index());
    }
}

// ---- CCR computation ----

#[cfg(feature = "runtime-config")]
fn compute_ccr(pclk3: u32, target_freq: u32) -> Option<u32> {
    if target_freq == 0 || pclk3 == 0 {
        return None;
    }

    let scl_cnt: u32 = 5;
    let dfnsum: u32 = 0;
    let max_scl_sum: u32 = 31 * 2;

    let mut presc: u32 = 0;
    while presc < 8 {
        let divsum: u32 = if presc == 0 { 3 } else { 2 };
        let clkdiv = 1u32 << presc;
        let i2c_clk = pclk3 / clkdiv;
        let period = i2c_clk / target_freq;
        let overhead = 2 * divsum + 2 * dfnsum + scl_cnt;

        if period <= overhead {
            presc += 1;
            continue;
        }

        let scl_high = period - overhead;
        if scl_high > max_scl_sum {
            presc += 1;
            continue;
        }

        let shighw = scl_high / 2;
        let sloww = scl_high - shighw;
        return Some(sloww | (shighw << 8) | (presc << 16));
    }

    None
}

// ---- I2C driver ----

#[allow(dead_code)]
pub struct I2c<'d, T: Instance> {
    _phantom: PhantomData<&'d mut T>,
    base: u32,
    ccr: u32,
    scl_port: gpio::Port,
    scl_pin: u8,
    sda_port: gpio::Port,
    sda_pin: u8,
    scl_af: u8,
    sda_af: u8,
}

#[cfg(feature = "static-config")]
#[derive(Clone, Copy)]
struct StaticI2cConfig {
    scl_port: u8,
    scl_pin: u8,
    scl_pcr: u16,
    scl_pfsr: u16,
    sda_port: u8,
    sda_pin: u8,
    sda_pcr: u16,
    sda_pfsr: u16,
    ccr: u32,
    fltr: u32,
    cr3: u32,
    bus_recovery: bool,
}

#[cfg(feature = "static-config")]
fn static_i2c_config(base: u32) -> Option<StaticI2cConfig> {
    match base {
        0x4004_E000 if crate::board_config::i2c1::ENABLED => Some(StaticI2cConfig {
            scl_port: crate::board_config::i2c1::SCL_PORT,
            scl_pin: crate::board_config::i2c1::SCL_PIN,
            scl_pcr: crate::board_config::i2c1::SCL_PCR,
            scl_pfsr: crate::board_config::i2c1::SCL_PFSR,
            sda_port: crate::board_config::i2c1::SDA_PORT,
            sda_pin: crate::board_config::i2c1::SDA_PIN,
            sda_pcr: crate::board_config::i2c1::SDA_PCR,
            sda_pfsr: crate::board_config::i2c1::SDA_PFSR,
            ccr: crate::board_config::i2c1::CCR,
            fltr: crate::board_config::i2c1::FLTR,
            cr3: crate::board_config::i2c1::CR3,
            bus_recovery: crate::board_config::i2c1::BUS_RECOVERY,
        }),
        0x4004_E800 if crate::board_config::i2c3::ENABLED => Some(StaticI2cConfig {
            scl_port: crate::board_config::i2c3::SCL_PORT,
            scl_pin: crate::board_config::i2c3::SCL_PIN,
            scl_pcr: crate::board_config::i2c3::SCL_PCR,
            scl_pfsr: crate::board_config::i2c3::SCL_PFSR,
            sda_port: crate::board_config::i2c3::SDA_PORT,
            sda_pin: crate::board_config::i2c3::SDA_PIN,
            sda_pcr: crate::board_config::i2c3::SDA_PCR,
            sda_pfsr: crate::board_config::i2c3::SDA_PFSR,
            ccr: crate::board_config::i2c3::CCR,
            fltr: crate::board_config::i2c3::FLTR,
            cr3: crate::board_config::i2c3::CR3,
            bus_recovery: crate::board_config::i2c3::BUS_RECOVERY,
        }),
        _ => None,
    }
}

impl<'d, T: Instance> I2c<'d, T> {
    #[inline(always)]
    fn regs(&self) -> &RegisterBlock {
        regs_from_base(self.base)
    }

    /// Create a fully-configured I2C master.
    ///
    /// Pin AF values are resolved automatically from the pin traits.
    /// Pass `Some(priority)` to wire INTC/NVIC for interrupt-driven operation.
    pub fn new<SDA: SdaPin<T>, SCL: SclPin<T>>(
        _i2c: Peri<'d, T>,
        sda_pin: Peri<'_, SDA>,
        scl_pin: Peri<'_, SCL>,
        config: Config,
        irq_priority: Option<u8>,
    ) -> Result<Self, I2cError> {
        let base = T::base_addr();

        #[cfg(feature = "static-config")]
        if let Some(static_config) = static_i2c_config(base) {
            let _ = (sda_pin, scl_pin, config);

            rcc::enable_peripheral(T::fcg_reg(), 1 << T::fcg_bit());

            let scl_port = gpio::port_from_index(static_config.scl_port);
            let sda_port = gpio::port_from_index(static_config.sda_port);

            if static_config.bus_recovery {
                gpio::configure_pin(
                    scl_port,
                    static_config.scl_pin,
                    Mode::Output,
                    Pull::Up,
                    OutputType::PushPull,
                );
                gpio::configure_pin(
                    sda_port,
                    static_config.sda_pin,
                    Mode::Input,
                    Pull::Up,
                    OutputType::PushPull,
                );
                gpio::set_pin_level(scl_port, static_config.scl_pin, true);
                cortex_m::asm::delay(500);

                for _ in 0..9 {
                    gpio::set_pin_level(scl_port, static_config.scl_pin, false);
                    cortex_m::asm::delay(500);
                    gpio::set_pin_level(scl_port, static_config.scl_pin, true);
                    cortex_m::asm::delay(500);
                    if gpio::read_pin_level(sda_port, static_config.sda_pin) {
                        break;
                    }
                }

                gpio::configure_pin(
                    sda_port,
                    static_config.sda_pin,
                    Mode::Output,
                    Pull::Up,
                    OutputType::PushPull,
                );
                gpio::set_pin_level(sda_port, static_config.sda_pin, false);
                cortex_m::asm::delay(500);
                gpio::set_pin_level(scl_port, static_config.scl_pin, true);
                cortex_m::asm::delay(500);
                gpio::set_pin_level(sda_port, static_config.sda_pin, true);
                cortex_m::asm::delay(500);
            }

            gpio::configure_pin_raw(
                scl_port,
                static_config.scl_pin,
                static_config.scl_pcr,
                static_config.scl_pfsr,
            );
            gpio::configure_pin_raw(
                sda_port,
                static_config.sda_pin,
                static_config.sda_pcr,
                static_config.sda_pfsr,
            );

            let i2c = Self {
                _phantom: PhantomData,
                base,
                ccr: static_config.ccr,
                scl_port,
                scl_pin: static_config.scl_pin,
                sda_port,
                sda_pin: static_config.sda_pin,
                scl_af: (static_config.scl_pfsr & 0x3F) as u8,
                sda_af: (static_config.sda_pfsr & 0x3F) as u8,
            };

            let r = i2c.regs();
            r.cr1().write(|w| unsafe { w.bits(0) });
            r.cr1().write(|w| w.swrst().set_bit());
            r.cr1().write(|w| unsafe { w.bits(0) });
            r.cr3().write(|w| unsafe { w.bits(static_config.cr3) });
            r.fltr().write(|w| unsafe { w.bits(static_config.fltr) });

            i2c.setup_irqs(irq_priority);
            return Ok(i2c);
        }

        #[cfg(feature = "runtime-config")]
        {
            let sda_af = SDA::af();
            let scl_af = SCL::af();

            let ccr = compute_ccr(rcc::pclk3_freq(), config.frequency_hz).ok_or(I2cError::InvalidSpeed)?;

            rcc::enable_peripheral(T::fcg_reg(), 1 << T::fcg_bit());

            let scl_port = scl_pin.port();
            let scl_num = scl_pin.pin();
            let sda_port = sda_pin.port();
            let sda_num = sda_pin.pin();

            // I2C bus recovery: clock SCL 9 times to release a stuck slave.
            gpio::configure_pin(scl_port, scl_num, Mode::Output, Pull::Up, OutputType::PushPull);
            gpio::configure_pin(sda_port, sda_num, Mode::Input, Pull::Up, OutputType::PushPull);
            gpio::set_pin_level(scl_port, scl_num, true);
            cortex_m::asm::delay(500);

            for _ in 0..9 {
                gpio::set_pin_level(scl_port, scl_num, false);
                cortex_m::asm::delay(500);
                gpio::set_pin_level(scl_port, scl_num, true);
                cortex_m::asm::delay(500);
                if gpio::read_pin_level(sda_port, sda_num) {
                    break;
                }
            }

            gpio::configure_pin(sda_port, sda_num, Mode::Output, Pull::Up, OutputType::PushPull);
            gpio::set_pin_level(sda_port, sda_num, false);
            cortex_m::asm::delay(500);
            gpio::set_pin_level(scl_port, scl_num, true);
            cortex_m::asm::delay(500);
            gpio::set_pin_level(sda_port, sda_num, true);
            cortex_m::asm::delay(500);

            gpio::configure_pin(
                scl_port,
                scl_num,
                Mode::Alternate(scl_af),
                Pull::Up,
                OutputType::OpenDrain,
            );
            gpio::configure_pin(
                sda_port,
                sda_num,
                Mode::Alternate(sda_af),
                Pull::Up,
                OutputType::OpenDrain,
            );

            let i2c = Self {
                _phantom: PhantomData,
                base,
                ccr,
                scl_port,
                scl_pin: scl_num,
                sda_port,
                sda_pin: sda_num,
                scl_af,
                sda_af,
            };

            let r = i2c.regs();
            r.cr1().write(|w| unsafe { w.bits(0) });
            r.cr1().write(|w| w.swrst().set_bit());
            r.cr1().write(|w| unsafe { w.bits(0) });
            r.cr3().write(|w| unsafe { w.bits(0) });
            r.fltr().write(|w| w.anfen().set_bit());

            i2c.setup_irqs(irq_priority);

            return Ok(i2c);
        }

        #[cfg(not(feature = "runtime-config"))]
        {
            panic!("I2C instance is not enabled in the static board config");
        }
    }

    fn setup_irqs(&self, irq_priority: Option<u8>) {
        if let Some(prio) = irq_priority {
            unsafe {
                crate::intc::irq_setup(T::rxi_irq(), T::rxi_source(), prio);
                crate::intc::irq_setup(T::txi_irq(), T::txi_source(), prio);
                crate::intc::irq_setup(T::tei_irq(), T::tei_source(), prio);
                crate::intc::irq_setup(T::eei_irq(), T::eei_source(), prio);
            }
        }
    }

    fn bus_init(&self) {
        let r = self.regs();
        r.cr1().modify(|_, w| w.swrst().clear_bit());
        r.cr1().modify(|_, w| w.pe().clear_bit());
        r.cr1().modify(|_, w| w.swrst().set_bit());
        r.cr1().modify(|_, w| w.pe().set_bit());
        r.cr3().modify(|_, w| w.facken().clear_bit());
        r.cr1().modify(|_, w| w.ack().clear_bit());
        r.ccr().write(|w| unsafe { w.bits(self.ccr) });
        r.fltr().write(|w| w.anfen().set_bit());
        r.cr1().modify(|_, w| w.swrst().clear_bit());
    }

    /// Yield in the polling loop. The interrupt infrastructure
    /// is wired but the blocking API uses pure polling (no CR2 IE bit
    /// manipulation) to avoid ISR/transfer interference.
    #[inline(always)]
    fn wait_event(&self) {
        cortex_m::asm::nop();
    }

    #[inline(always)]
    fn wait_tx_event(&self) {
        cortex_m::asm::nop();
    }

    #[inline(always)]
    fn wait_rx_event(&self) {
        cortex_m::asm::nop();
    }

    #[allow(dead_code)]
    fn gpio_bus_recovery(&self) {
        gpio::configure_pin(
            self.scl_port,
            self.scl_pin,
            gpio::Mode::Output,
            gpio::Pull::Up,
            gpio::OutputType::PushPull,
        );
        gpio::set_pin_level(self.scl_port, self.scl_pin, true);
        cortex_m::asm::delay(500);

        for _ in 0..9 {
            gpio::set_pin_level(self.scl_port, self.scl_pin, false);
            cortex_m::asm::delay(500);
            gpio::set_pin_level(self.scl_port, self.scl_pin, true);
            cortex_m::asm::delay(500);
            if gpio::read_pin_level(self.sda_port, self.sda_pin) {
                break;
            }
        }

        gpio::configure_pin(
            self.sda_port,
            self.sda_pin,
            gpio::Mode::Output,
            gpio::Pull::Up,
            gpio::OutputType::PushPull,
        );
        gpio::set_pin_level(self.sda_port, self.sda_pin, false);
        cortex_m::asm::delay(500);
        gpio::set_pin_level(self.scl_port, self.scl_pin, true);
        cortex_m::asm::delay(500);
        gpio::set_pin_level(self.sda_port, self.sda_pin, true);
        cortex_m::asm::delay(500);

        gpio::configure_pin(
            self.scl_port,
            self.scl_pin,
            gpio::Mode::Alternate(self.scl_af),
            gpio::Pull::Up,
            gpio::OutputType::OpenDrain,
        );
        gpio::configure_pin(
            self.sda_port,
            self.sda_pin,
            gpio::Mode::Alternate(self.sda_af),
            gpio::Pull::Up,
            gpio::OutputType::OpenDrain,
        );
    }

    pub fn dump_regs(&self) -> (u32, u32, u32, u32, u32) {
        let r = self.regs();
        (
            r.cr1().read().bits(),
            r.cr3().read().bits(),
            r.sr().read().bits(),
            r.ccr().read().bits(),
            r.fltr().read().bits(),
        )
    }

    fn bus_finish(&self) {
        let r = self.regs();
        r.cr2().write(|w| unsafe { w.bits(0) });
        r.cr1().modify(|_, w| w.pe().clear_bit());
    }

    fn check_errors(&self) -> Result<(), I2cError> {
        let sr = self.regs().sr().read();
        if sr.arlof().bit() {
            self.regs().clr().write(|w| w.arlofclr().set_bit());
            return Err(I2cError::Arbitration);
        }
        if sr.nackf().bit() {
            self.regs().clr().write(|w| w.nackfclr().set_bit());
            return Err(I2cError::Nack);
        }
        Ok(())
    }

    fn generate_start(&self) -> Result<(), I2cError> {
        let r = self.regs();
        if r.cr1().read().stop().bit() {
            r.cr1().modify(|_, w| w.stop().clear_bit());
        }
        r.clr().write(|w| w.startfclr().set_bit());
        r.cr1().modify(|_, w| w.start().set_bit());

        let mut timeout = 100_000u32;
        while !r.sr().read().startf().bit() {
            self.check_errors()?;
            timeout -= 1;
            if timeout == 0 {
                return Err(I2cError::Bus);
            }
            self.wait_event();
        }
        r.clr().write(|w| w.startfclr().set_bit());
        Ok(())
    }

    fn generate_restart(&self) -> Result<(), I2cError> {
        let r = self.regs();
        r.clr().write(|w| w.startfclr().set_bit());
        r.cr1().modify(|_, w| w.restart().set_bit());

        let mut timeout = 100_000u32;
        while !r.sr().read().startf().bit() {
            self.check_errors()?;
            timeout -= 1;
            if timeout == 0 {
                return Err(I2cError::Bus);
            }
            self.wait_event();
        }
        r.clr().write(|w| w.startfclr().set_bit());
        Ok(())
    }

    fn send_address_write(&self, addr: u8) -> Result<(), I2cError> {
        let byte = (addr << 1) | 0;
        self.regs().dtr().write(|w| unsafe { w.dt().bits(byte) });
        let mut timeout = 100_000u32;
        while !self.regs().sr().read().tendf().bit() {
            self.check_errors()?;
            timeout -= 1;
            if timeout == 0 {
                return Err(I2cError::Bus);
            }
            self.wait_tx_event();
        }
        self.check_errors()?;
        self.regs().clr().write(|w| w.tendfclr().set_bit());
        Ok(())
    }

    fn send_address_read(&self, addr: u8) -> Result<(), I2cError> {
        let r = self.regs();

        let byte = (addr << 1) | 1;
        r.dtr().write(|w| unsafe { w.dt().bits(byte) });
        let mut timeout = 100_000u32;
        loop {
            let sr = r.sr().read();
            if sr.tendf().bit() || sr.rfullf().bit() {
                break;
            }
            self.check_errors()?;
            timeout -= 1;
            if timeout == 0 {
                return Err(I2cError::Bus);
            }
            cortex_m::asm::nop();
        }
        self.check_errors()?;
        if r.sr().read().tendf().bit() {
            r.clr().write(|w| w.tendfclr().set_bit());
        }
        Ok(())
    }

    fn send_byte(&self, byte: u8) -> Result<(), I2cError> {
        let r = self.regs();
        let mut timeout = 100_000u32;
        while !r.sr().read().temptyf().bit() {
            self.check_errors()?;
            timeout -= 1;
            if timeout == 0 {
                return Err(I2cError::Bus);
            }
            self.wait_tx_event();
        }
        r.dtr().write(|w| unsafe { w.dt().bits(byte) });
        Ok(())
    }

    fn wait_tx_complete(&self) -> Result<(), I2cError> {
        let r = self.regs();
        let mut timeout = 100_000u32;
        while !r.sr().read().tendf().bit() {
            self.check_errors()?;
            timeout -= 1;
            if timeout == 0 {
                return Err(I2cError::Bus);
            }
            self.wait_tx_event();
        }
        r.clr().write(|w| w.tendfclr().set_bit());
        Ok(())
    }

    fn recv_byte(&self, ack: bool) -> Result<u8, I2cError> {
        let r = self.regs();
        if !ack {
            r.cr1().modify(|_, w| w.ack().set_bit());
        }
        let mut timeout = 100_000u32;
        while !r.sr().read().rfullf().bit() {
            self.check_errors()?;
            timeout -= 1;
            if timeout == 0 {
                return Err(I2cError::Bus);
            }
            self.wait_rx_event();
        }
        let byte = r.drr().read().dr().bits();
        if !ack {
            r.cr1().modify(|_, w| w.ack().clear_bit());
        }
        Ok(byte)
    }

    fn generate_stop(&self) -> Result<(), I2cError> {
        let r = self.regs();
        r.cr1().modify(|_, w| w.stop().set_bit());
        let mut timeout = 100_000u32;
        while !r.sr().read().stopf().bit() {
            timeout -= 1;
            if timeout == 0 {
                return Err(I2cError::Bus);
            }
            self.wait_event();
        }
        r.clr().write(|w| w.stopfclr().set_bit());
        Ok(())
    }

    pub fn blocking_write(&mut self, addr: u8, data: &[u8]) -> Result<(), I2cError> {
        self.bus_init();
        self.generate_start()?;
        self.send_address_write(addr)?;
        for &byte in data {
            self.send_byte(byte)?;
        }
        self.wait_tx_complete()?;
        self.generate_stop()?;
        self.bus_finish();
        Ok(())
    }

    pub fn blocking_read(&mut self, addr: u8, data: &mut [u8]) -> Result<(), I2cError> {
        self.bus_init();
        let len = data.len();
        if len == 1 {
            self.regs().cr1().modify(|_, w| w.ack().set_bit());
        }
        self.generate_start()?;
        self.send_address_read(addr)?;
        for (i, byte) in data.iter_mut().enumerate() {
            let last = i == len - 1;
            *byte = self.recv_byte(!last)?;
        }
        self.generate_stop()?;
        self.bus_finish();
        Ok(())
    }

    pub fn blocking_write_read(&mut self, addr: u8, write_data: &[u8], read_data: &mut [u8]) -> Result<(), I2cError> {
        self.bus_init();
        self.generate_start()?;
        self.send_address_write(addr)?;
        for &byte in write_data {
            self.send_byte(byte)?;
        }
        self.wait_tx_complete()?;
        let read_len = read_data.len();
        self.generate_restart()?;
        if read_len == 1 {
            self.regs().cr1().modify(|_, w| w.ack().set_bit());
        }
        self.send_address_read(addr)?;
        for (i, byte) in read_data.iter_mut().enumerate() {
            let last = i == read_len - 1;
            *byte = self.recv_byte(!last)?;
        }
        self.generate_stop()?;
        self.bus_finish();
        Ok(())
    }

    // ---- Async primitives ----

    /// Core async wait: registers waker, enables the relevant interrupt(s),
    /// then yields until `check()` returns true or an error is detected.
    async fn async_wait_flag(&self, check: impl Fn() -> bool, enable_irq: impl Fn()) -> Result<(), I2cError> {
        poll_fn(|cx| {
            if check() {
                return Poll::Ready(Ok(()));
            }
            if let Err(e) = self.check_errors() {
                return Poll::Ready(Err(e));
            }
            I2C_WAKERS[T::index()].register(cx.waker());
            enable_irq();
            if check() {
                return Poll::Ready(Ok(()));
            }
            if let Err(e) = self.check_errors() {
                return Poll::Ready(Err(e));
            }
            Poll::Pending
        })
        .await
    }

    async fn async_generate_start(&self) -> Result<(), I2cError> {
        let r = self.regs();
        if r.cr1().read().stop().bit() {
            r.cr1().modify(|_, w| w.stop().clear_bit());
        }
        r.clr().write(|w| w.startfclr().set_bit());
        r.cr1().modify(|_, w| w.start().set_bit());
        self.async_wait_flag(
            || self.regs().sr().read().startf().bit(),
            || {
                self.regs().cr2().modify(|_, w| w.startie().set_bit());
            },
        )
        .await?;
        r.clr().write(|w| w.startfclr().set_bit());
        Ok(())
    }

    async fn async_generate_restart(&self) -> Result<(), I2cError> {
        let r = self.regs();
        r.clr().write(|w| w.startfclr().set_bit());
        r.cr1().modify(|_, w| w.restart().set_bit());
        self.async_wait_flag(
            || self.regs().sr().read().startf().bit(),
            || {
                self.regs().cr2().modify(|_, w| w.startie().set_bit());
            },
        )
        .await?;
        r.clr().write(|w| w.startfclr().set_bit());
        Ok(())
    }

    async fn async_send_address_write(&self, addr: u8) -> Result<(), I2cError> {
        let byte = (addr << 1) | 0;
        self.regs().dtr().write(|w| unsafe { w.dt().bits(byte) });
        self.async_wait_flag(
            || self.regs().sr().read().tendf().bit(),
            || {
                self.regs().cr2().modify(|_, w| w.tendie().set_bit());
            },
        )
        .await?;
        self.check_errors()?;
        self.regs().clr().write(|w| w.tendfclr().set_bit());
        Ok(())
    }

    async fn async_send_address_read(&self, addr: u8) -> Result<(), I2cError> {
        let r = self.regs();
        let byte = (addr << 1) | 1;
        r.dtr().write(|w| unsafe { w.dt().bits(byte) });
        self.async_wait_flag(
            || {
                let sr = self.regs().sr().read();
                sr.tendf().bit() || sr.rfullf().bit()
            },
            || {
                self.regs()
                    .cr2()
                    .modify(|_, w| w.tendie().set_bit().rfullie().set_bit());
            },
        )
        .await?;
        self.check_errors()?;
        if r.sr().read().tendf().bit() {
            r.clr().write(|w| w.tendfclr().set_bit());
        }
        Ok(())
    }

    async fn async_send_byte(&self, byte: u8) -> Result<(), I2cError> {
        let r = self.regs();
        self.async_wait_flag(
            || self.regs().sr().read().temptyf().bit(),
            || {
                self.regs().cr2().modify(|_, w| w.temptyie().set_bit());
            },
        )
        .await?;
        r.dtr().write(|w| unsafe { w.dt().bits(byte) });
        Ok(())
    }

    async fn async_wait_tx_complete(&self) -> Result<(), I2cError> {
        self.async_wait_flag(
            || self.regs().sr().read().tendf().bit(),
            || {
                self.regs().cr2().modify(|_, w| w.tendie().set_bit());
            },
        )
        .await?;
        self.regs().clr().write(|w| w.tendfclr().set_bit());
        Ok(())
    }

    async fn async_recv_byte(&self, ack: bool) -> Result<u8, I2cError> {
        let r = self.regs();
        if !ack {
            r.cr1().modify(|_, w| w.ack().set_bit());
        }
        self.async_wait_flag(
            || self.regs().sr().read().rfullf().bit(),
            || {
                self.regs().cr2().modify(|_, w| w.rfullie().set_bit());
            },
        )
        .await?;
        let byte = r.drr().read().dr().bits();
        if !ack {
            r.cr1().modify(|_, w| w.ack().clear_bit());
        }
        Ok(byte)
    }

    async fn async_generate_stop(&self) -> Result<(), I2cError> {
        let r = self.regs();
        r.cr1().modify(|_, w| w.stop().set_bit());
        self.async_wait_flag(
            || self.regs().sr().read().stopf().bit(),
            || {
                self.regs().cr2().modify(|_, w| w.stopie().set_bit());
            },
        )
        .await?;
        r.clr().write(|w| w.stopfclr().set_bit());
        Ok(())
    }

    // ---- Public async API ----

    pub async fn async_write(&mut self, addr: u8, data: &[u8]) -> Result<(), I2cError> {
        self.bus_init();
        self.async_generate_start().await?;
        self.async_send_address_write(addr).await?;
        for &byte in data {
            self.async_send_byte(byte).await?;
        }
        self.async_wait_tx_complete().await?;
        self.async_generate_stop().await?;
        self.bus_finish();
        Ok(())
    }

    pub async fn async_read(&mut self, addr: u8, data: &mut [u8]) -> Result<(), I2cError> {
        self.bus_init();
        let len = data.len();
        if len == 1 {
            self.regs().cr1().modify(|_, w| w.ack().set_bit());
        }
        self.async_generate_start().await?;
        self.async_send_address_read(addr).await?;
        for (i, byte) in data.iter_mut().enumerate() {
            let last = i == len - 1;
            *byte = self.async_recv_byte(!last).await?;
        }
        self.async_generate_stop().await?;
        self.bus_finish();
        Ok(())
    }

    pub async fn async_write_read(
        &mut self,
        addr: u8,
        write_data: &[u8],
        read_data: &mut [u8],
    ) -> Result<(), I2cError> {
        self.bus_init();
        self.async_generate_start().await?;
        self.async_send_address_write(addr).await?;
        for &byte in write_data {
            self.async_send_byte(byte).await?;
        }
        self.async_wait_tx_complete().await?;
        let read_len = read_data.len();
        self.async_generate_restart().await?;
        if read_len == 1 {
            self.regs().cr1().modify(|_, w| w.ack().set_bit());
        }
        self.async_send_address_read(addr).await?;
        for (i, byte) in read_data.iter_mut().enumerate() {
            let last = i == read_len - 1;
            *byte = self.async_recv_byte(!last).await?;
        }
        self.async_generate_stop().await?;
        self.bus_finish();
        Ok(())
    }

    /// Async transaction composing multiple operations (for embedded_hal_async).
    async fn async_transaction(
        &mut self,
        address: u8,
        operations: &mut [embedded_hal::i2c::Operation<'_>],
    ) -> Result<(), I2cError> {
        let op_count = operations.len();
        if op_count == 0 {
            return Ok(());
        }

        self.bus_init();

        for (i, op) in operations.iter_mut().enumerate() {
            let is_first = i == 0;
            let is_last_op = i == op_count - 1;

            if is_first {
                self.async_generate_start().await?;
            } else {
                self.async_generate_restart().await?;
            }

            match op {
                embedded_hal::i2c::Operation::Write(data) => {
                    self.async_send_address_write(address).await?;
                    for &byte in data.iter() {
                        self.async_send_byte(byte).await?;
                    }
                    self.async_wait_tx_complete().await?;
                }
                embedded_hal::i2c::Operation::Read(data) => {
                    let read_len = data.len();
                    if read_len == 1 && is_last_op {
                        self.regs().cr1().modify(|_, w| w.ack().set_bit());
                    }
                    self.async_send_address_read(address).await?;
                    for (j, byte) in data.iter_mut().enumerate() {
                        let last_byte = j == read_len - 1;
                        let send_ack = !(last_byte && is_last_op);
                        *byte = self.async_recv_byte(send_ack).await?;
                    }
                }
            }
        }

        self.async_generate_stop().await?;
        self.bus_finish();
        Ok(())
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

        self.bus_init();

        for (i, op) in operations.iter_mut().enumerate() {
            let is_first = i == 0;
            let is_last_op = i == op_count - 1;

            if is_first {
                self.generate_start()?;
            } else {
                self.generate_restart()?;
            }

            match op {
                embedded_hal::i2c::Operation::Write(data) => {
                    self.send_address_write(address)?;
                    for &byte in data.iter() {
                        self.send_byte(byte)?;
                    }
                    self.wait_tx_complete()?;
                }
                embedded_hal::i2c::Operation::Read(data) => {
                    let read_len = data.len();
                    if read_len == 1 && is_last_op {
                        self.regs().cr1().modify(|_, w| w.ack().set_bit());
                    }
                    self.send_address_read(address)?;
                    for (j, byte) in data.iter_mut().enumerate() {
                        let last_byte = j == read_len - 1;
                        let send_ack = !(last_byte && is_last_op);
                        *byte = self.recv_byte(send_ack)?;
                    }
                }
            }
        }

        self.generate_stop()?;
        self.bus_finish();
        Ok(())
    }
}

impl<T: Instance> embedded_hal_async::i2c::I2c for I2c<'_, T> {
    async fn transaction(
        &mut self,
        address: u8,
        operations: &mut [embedded_hal::i2c::Operation<'_>],
    ) -> Result<(), Self::Error> {
        self.async_transaction(address, operations).await
    }
}
