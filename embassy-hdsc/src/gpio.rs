use core::convert::Infallible;

use embassy_hal_internal::{Peri, PeripheralType};

use crate::pac::port::RegisterBlock as PortRegs;

// PCR/PFSR layout: each pin has PCR(u16) + PFSR(u16) = 4 bytes.
// PCRs start at PORT_BASE + 0x400 (pcra0). Ports are contiguous: A, B, C, D, E, H.
const PCR_START_OFFSET: usize = 0x400;
const PCR_STRIDE: usize = 4; // per pin
const PINS_PER_PORT: usize = 16;
const PORT_STRIDE: usize = PCR_STRIDE * PINS_PER_PORT; // 64 bytes per port

#[inline(always)]
fn port_regs() -> &'static PortRegs {
    unsafe { &*crate::pac::Port::ptr() }
}

#[inline(always)]
fn port_base() -> usize {
    crate::pac::Port::ptr() as usize
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Port {
    A = 0,
    B = 1,
    C = 2,
    D = 3,
    E = 4,
    H = 5,
}

#[cfg(feature = "static-config")]
pub(crate) fn port_from_index(index: u8) -> Port {
    match index {
        0 => Port::A,
        1 => Port::B,
        2 => Port::C,
        3 => Port::D,
        4 => Port::E,
        _ => Port::H,
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Pull {
    None,
    Up,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum OutputType {
    PushPull,
    OpenDrain,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Mode {
    Input,
    Output,
    Analog,
    Alternate(u8),
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Level {
    Low,
    High,
}

impl From<bool> for Level {
    fn from(val: bool) -> Self {
        if val {
            Level::High
        } else {
            Level::Low
        }
    }
}

impl From<Level> for bool {
    fn from(level: Level) -> bool {
        match level {
            Level::Low => false,
            Level::High => true,
        }
    }
}

/// Unlock GPIO registers for writing.
pub fn gpio_unlock() {
    let r = port_regs();
    r.pwpr().write(|w| unsafe { w.wp().bits(0xA5).we().set_bit() });
}

/// Lock GPIO registers.
pub fn gpio_lock() {
    let r = port_regs();
    r.pwpr().write(|w| unsafe { w.wp().bits(0xA5) });
}

#[allow(dead_code)]
pub(crate) fn gpio_unlock_raw() {
    gpio_unlock();
}

#[allow(dead_code)]
pub(crate) fn gpio_lock_raw() {
    gpio_lock();
}

fn pcr_addr(port: Port, pin: u8) -> *mut u16 {
    let port_idx = port as usize;
    (port_base() + PCR_START_OFFSET + port_idx * PORT_STRIDE + pin as usize * PCR_STRIDE) as *mut u16
}

fn pfsr_addr(port: Port, pin: u8) -> *mut u16 {
    (pcr_addr(port, pin) as usize + 2) as *mut u16
}

/// Drive an output pin high or low using POSR (set) / PORR (reset) registers.
pub fn set_pin_level(port: Port, pin: u8, high: bool) {
    let r = port_regs();
    let val = 1u16 << pin;
    if high {
        match port {
            Port::A => r.posra().write(|w| unsafe { w.bits(val) }),
            Port::B => r.posrb().write(|w| unsafe { w.bits(val) }),
            Port::C => r.posrc().write(|w| unsafe { w.bits(val) }),
            Port::D => r.posrd().write(|w| unsafe { w.bits(val) }),
            Port::E => r.posre().write(|w| unsafe { w.bits(val) }),
            Port::H => r.posrh().write(|w| unsafe { w.bits(val) }),
        };
    } else {
        match port {
            Port::A => r.porra().write(|w| unsafe { w.bits(val) }),
            Port::B => r.porrb().write(|w| unsafe { w.bits(val) }),
            Port::C => r.porrc().write(|w| unsafe { w.bits(val) }),
            Port::D => r.porrd().write(|w| unsafe { w.bits(val) }),
            Port::E => r.porre().write(|w| unsafe { w.bits(val) }),
            Port::H => r.porrh().write(|w| unsafe { w.bits(val) }),
        };
    }
}

/// Read the current input level of a pin via PIDR.
pub fn read_pin_level(port: Port, pin: u8) -> bool {
    let r = port_regs();
    let pidr = match port {
        Port::A => r.pidra().read().bits(),
        Port::B => r.pidrb().read().bits(),
        Port::C => r.pidrc().read().bits(),
        Port::D => r.pidrd().read().bits(),
        Port::E => r.pidre().read().bits(),
        Port::H => r.pidrh().read().bits(),
    };
    pidr & (1u16 << pin) != 0
}

/// Configure a pin's mode, pull, output type, and alternate function.
///
/// Uses individual read-modify-write operations matching Zephyr's LL GPIO driver
/// to avoid hardware glitches when reconfiguring active peripheral pins.
pub fn configure_pin(port: Port, pin: u8, mode: Mode, pull: Pull, otype: OutputType) {
    gpio_unlock();

    unsafe {
        let pcr = pcr_addr(port, pin);
        let pfsr = pfsr_addr(port, pin);

        // 1. Output type (NOD bit 2)
        let v = core::ptr::read_volatile(pcr);
        match otype {
            OutputType::OpenDrain => core::ptr::write_volatile(pcr, v | (1u16 << 2)),
            OutputType::PushPull => core::ptr::write_volatile(pcr, v & !(1u16 << 2)),
        }

        // 2. Pull (PUU bit 6)
        let v = core::ptr::read_volatile(pcr);
        match pull {
            Pull::Up => core::ptr::write_volatile(pcr, v | (1u16 << 6)),
            Pull::None => core::ptr::write_volatile(pcr, v & !(1u16 << 6)),
        }

        // 3. Mode (PCR bits)
        match mode {
            Mode::Input => {
                let v = core::ptr::read_volatile(pcr);
                core::ptr::write_volatile(pcr, v & !((1u16 << 15) | (1u16 << 14) | (1u16 << 1)));
            }
            Mode::Output => {
                let v = core::ptr::read_volatile(pcr);
                core::ptr::write_volatile(pcr, v & !((1u16 << 15) | (1u16 << 14) | (1u16 << 9)));
                let v = core::ptr::read_volatile(pcr);
                core::ptr::write_volatile(pcr, v | (1u16 << 1)); // POUTE
                let v = core::ptr::read_volatile(pcr);
                core::ptr::write_volatile(pcr, (v & !(0x03u16 << 4)) | (2u16 << 4));
                // DRV=HIGH
            }
            Mode::Analog => {
                let v = core::ptr::read_volatile(pcr);
                core::ptr::write_volatile(pcr, v | (1u16 << 15)); // DDIS
            }
            Mode::Alternate(_) => {
                let v = core::ptr::read_volatile(pcr);
                core::ptr::write_volatile(pcr, v & !(1u16 << 15)); // clear DDIS only
            }
        }

        // 4. Alternate function (PFSR) - only for Alternate mode
        if let Mode::Alternate(af) = mode {
            let af_val = af & 0x3F;
            let v = core::ptr::read_volatile(pfsr);
            if af & 0x80 != 0 {
                core::ptr::write_volatile(pfsr, v | (1u16 << 8));
            } else {
                core::ptr::write_volatile(pfsr, v & !(1u16 << 8));
            }
            let v = core::ptr::read_volatile(pfsr);
            core::ptr::write_volatile(pfsr, (v & !0x3Fu16) | (af_val as u16));
        }
    }

    gpio_lock();
}

/// Configure a pin from host-generated PCR/PFSR register values.
#[cfg(feature = "static-config")]
pub fn configure_pin_raw(port: Port, pin: u8, pcr_bits: u16, pfsr_bits: u16) {
    gpio_unlock();

    unsafe {
        core::ptr::write_volatile(pcr_addr(port, pin), pcr_bits);
        core::ptr::write_volatile(pfsr_addr(port, pin), pfsr_bits);
    }

    gpio_lock();
}

pub(crate) trait SealedPin {
    fn port(&self) -> Port;
    fn pin(&self) -> u8;
}

#[allow(private_bounds)]
pub trait GpioPin: SealedPin + PeripheralType + Into<AnyPin> + 'static {
    fn degrade(self) -> AnyPin {
        AnyPin {
            port: self.port(),
            pin: self.pin(),
        }
    }
}

#[derive(Clone, Copy)]
pub struct AnyPin {
    port: Port,
    pin: u8,
}

impl AnyPin {
    pub fn port(&self) -> Port {
        self.port
    }
    pub fn pin_num(&self) -> u8 {
        self.pin
    }
}

impl SealedPin for AnyPin {
    fn port(&self) -> Port {
        self.port
    }
    fn pin(&self) -> u8 {
        self.pin
    }
}

impl PeripheralType for AnyPin {}

impl GpioPin for AnyPin {}

macro_rules! impl_pin {
    ($name:ident, $port:expr, $pin_num:expr) => {
        impl SealedPin for crate::chips::hc32f460::peripherals::$name {
            fn port(&self) -> Port {
                $port
            }
            fn pin(&self) -> u8 {
                $pin_num
            }
        }
        impl GpioPin for crate::chips::hc32f460::peripherals::$name {}
        impl From<crate::chips::hc32f460::peripherals::$name> for AnyPin {
            fn from(_p: crate::chips::hc32f460::peripherals::$name) -> Self {
                AnyPin {
                    port: $port,
                    pin: $pin_num,
                }
            }
        }
    };
}

// Port A
impl_pin!(PA0, Port::A, 0);
impl_pin!(PA1, Port::A, 1);
impl_pin!(PA2, Port::A, 2);
impl_pin!(PA3, Port::A, 3);
impl_pin!(PA4, Port::A, 4);
impl_pin!(PA5, Port::A, 5);
impl_pin!(PA6, Port::A, 6);
impl_pin!(PA7, Port::A, 7);
impl_pin!(PA8, Port::A, 8);
impl_pin!(PA9, Port::A, 9);
impl_pin!(PA10, Port::A, 10);
impl_pin!(PA11, Port::A, 11);
impl_pin!(PA12, Port::A, 12);
impl_pin!(PA13, Port::A, 13);
impl_pin!(PA14, Port::A, 14);
impl_pin!(PA15, Port::A, 15);

// Port B
impl_pin!(PB0, Port::B, 0);
impl_pin!(PB1, Port::B, 1);
impl_pin!(PB2, Port::B, 2);
impl_pin!(PB3, Port::B, 3);
impl_pin!(PB4, Port::B, 4);
impl_pin!(PB5, Port::B, 5);
impl_pin!(PB6, Port::B, 6);
impl_pin!(PB7, Port::B, 7);
impl_pin!(PB8, Port::B, 8);
impl_pin!(PB9, Port::B, 9);
impl_pin!(PB10, Port::B, 10);
impl_pin!(PB11, Port::B, 11);
impl_pin!(PB12, Port::B, 12);
impl_pin!(PB13, Port::B, 13);
impl_pin!(PB14, Port::B, 14);
impl_pin!(PB15, Port::B, 15);

// Port C
impl_pin!(PC0, Port::C, 0);
impl_pin!(PC1, Port::C, 1);
impl_pin!(PC2, Port::C, 2);
impl_pin!(PC3, Port::C, 3);
impl_pin!(PC4, Port::C, 4);
impl_pin!(PC5, Port::C, 5);
impl_pin!(PC6, Port::C, 6);
impl_pin!(PC7, Port::C, 7);
impl_pin!(PC8, Port::C, 8);
impl_pin!(PC9, Port::C, 9);
impl_pin!(PC10, Port::C, 10);
impl_pin!(PC11, Port::C, 11);
impl_pin!(PC12, Port::C, 12);
impl_pin!(PC13, Port::C, 13);
impl_pin!(PC14, Port::C, 14);
impl_pin!(PC15, Port::C, 15);

// Port D
impl_pin!(PD0, Port::D, 0);
impl_pin!(PD1, Port::D, 1);
impl_pin!(PD2, Port::D, 2);
impl_pin!(PD3, Port::D, 3);
impl_pin!(PD4, Port::D, 4);
impl_pin!(PD5, Port::D, 5);
impl_pin!(PD6, Port::D, 6);
impl_pin!(PD7, Port::D, 7);
impl_pin!(PD8, Port::D, 8);
impl_pin!(PD9, Port::D, 9);
impl_pin!(PD10, Port::D, 10);
impl_pin!(PD11, Port::D, 11);
impl_pin!(PD12, Port::D, 12);
impl_pin!(PD13, Port::D, 13);
impl_pin!(PD14, Port::D, 14);
impl_pin!(PD15, Port::D, 15);

// Port E
impl_pin!(PE0, Port::E, 0);
impl_pin!(PE1, Port::E, 1);
impl_pin!(PE2, Port::E, 2);
impl_pin!(PE3, Port::E, 3);
impl_pin!(PE4, Port::E, 4);
impl_pin!(PE5, Port::E, 5);
impl_pin!(PE6, Port::E, 6);
impl_pin!(PE7, Port::E, 7);
impl_pin!(PE8, Port::E, 8);
impl_pin!(PE9, Port::E, 9);
impl_pin!(PE10, Port::E, 10);
impl_pin!(PE11, Port::E, 11);
impl_pin!(PE12, Port::E, 12);
impl_pin!(PE13, Port::E, 13);
impl_pin!(PE14, Port::E, 14);
impl_pin!(PE15, Port::E, 15);

// Port H
impl_pin!(PH0, Port::H, 0);
impl_pin!(PH1, Port::H, 1);
impl_pin!(PH2, Port::H, 2);

/// Flexible GPIO pin driver that supports multiple modes.
pub struct Flex<'d> {
    pin: Peri<'d, AnyPin>,
}

impl<'d> Flex<'d> {
    pub fn new(pin: Peri<'d, impl GpioPin>) -> Self {
        Self { pin: pin.into() }
    }

    pub fn set_as_input(&mut self, pull: Pull) {
        configure_pin(self.pin.port(), self.pin.pin(), Mode::Input, pull, OutputType::PushPull);
    }

    pub fn set_as_output(&mut self, otype: OutputType) {
        configure_pin(self.pin.port(), self.pin.pin(), Mode::Output, Pull::None, otype);
    }

    pub fn is_high(&self) -> bool {
        read_pin_level(self.pin.port(), self.pin.pin())
    }

    pub fn is_low(&self) -> bool {
        !self.is_high()
    }

    pub fn set_high(&mut self) {
        set_pin_level(self.pin.port(), self.pin.pin(), true);
    }

    pub fn set_low(&mut self) {
        set_pin_level(self.pin.port(), self.pin.pin(), false);
    }

    pub fn set_level(&mut self, level: Level) {
        match level {
            Level::High => self.set_high(),
            Level::Low => self.set_low(),
        }
    }

    pub fn get_output_level(&self) -> Level {
        let r = port_regs();
        let podr = match self.pin.port() {
            Port::A => r.podra().read().bits(),
            Port::B => r.podrb().read().bits(),
            Port::C => r.podrc().read().bits(),
            Port::D => r.podrd().read().bits(),
            Port::E => r.podre().read().bits(),
            Port::H => r.podrh().read().bits(),
        };
        if (podr >> self.pin.pin()) & 1 != 0 {
            Level::High
        } else {
            Level::Low
        }
    }
}

/// Input-only GPIO pin.
pub struct Input<'d> {
    flex: Flex<'d>,
}

impl<'d> Input<'d> {
    pub fn new(pin: Peri<'d, impl GpioPin>, pull: Pull) -> Self {
        let mut flex = Flex::new(pin);
        flex.set_as_input(pull);
        Self { flex }
    }

    pub fn is_high(&self) -> bool {
        self.flex.is_high()
    }

    pub fn is_low(&self) -> bool {
        self.flex.is_low()
    }
}

impl embedded_hal::digital::ErrorType for Input<'_> {
    type Error = Infallible;
}

impl embedded_hal::digital::InputPin for Input<'_> {
    fn is_high(&mut self) -> Result<bool, Self::Error> {
        Ok((*self).is_high())
    }

    fn is_low(&mut self) -> Result<bool, Self::Error> {
        Ok((*self).is_low())
    }
}

/// Output GPIO pin.
pub struct Output<'d> {
    flex: Flex<'d>,
}

impl<'d> Output<'d> {
    pub fn new(pin: Peri<'d, impl GpioPin>, level: Level, otype: OutputType) -> Self {
        let mut flex = Flex::new(pin);
        flex.set_level(level);
        flex.set_as_output(otype);
        Self { flex }
    }

    pub fn set_high(&mut self) {
        self.flex.set_high()
    }

    pub fn set_low(&mut self) {
        self.flex.set_low()
    }

    pub fn set_level(&mut self, level: Level) {
        self.flex.set_level(level)
    }

    pub fn is_set_high(&self) -> bool {
        matches!(self.flex.get_output_level(), Level::High)
    }

    pub fn is_set_low(&self) -> bool {
        matches!(self.flex.get_output_level(), Level::Low)
    }
}

impl embedded_hal::digital::ErrorType for Output<'_> {
    type Error = Infallible;
}

impl embedded_hal::digital::OutputPin for Output<'_> {
    fn set_high(&mut self) -> Result<(), Self::Error> {
        self.set_high();
        Ok(())
    }

    fn set_low(&mut self) -> Result<(), Self::Error> {
        self.set_low();
        Ok(())
    }
}

impl embedded_hal::digital::StatefulOutputPin for Output<'_> {
    fn is_set_high(&mut self) -> Result<bool, Self::Error> {
        Ok((*self).is_set_high())
    }

    fn is_set_low(&mut self) -> Result<bool, Self::Error> {
        Ok((*self).is_set_low())
    }
}
