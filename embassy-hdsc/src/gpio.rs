use core::convert::Infallible;

use embassy_hal_internal::{Peri, PeripheralType};

// PORT base: 0x4005_3800
const PORT_BASE: usize = 0x4005_3800;

// Port data register offsets from PORT_BASE. Each port block is 0x10 bytes:
// PIDR(2) + pad(2) + PODR(2) + POER(2) + POSR(2) + PORR(2) + POTR(2) + pad(2) = 0x10
const PORT_A_OFFSET: usize = 0x00;
const PORT_B_OFFSET: usize = 0x10;
const PORT_C_OFFSET: usize = 0x20;
const PORT_D_OFFSET: usize = 0x30;
const PORT_E_OFFSET: usize = 0x40;
const PORT_H_OFFSET: usize = 0x50;

// PCR/PFSR register area starts after port data regs + gap
// From the PAC RegisterBlock: PCRs start after PWPR at offset determined by SVD.
// PORT_BASE + 0x400 = first PCR register (PCRA0), based on:
//   6 ports * 0x10 = 0x60, then 0x396 reserved, then PSPCR(2)+pad(2)+PCCR(2)+PINAER(2)+PWPR(2)+pad(2) = 12 bytes
//   0x60 + 0x396 + 12 = 0x408... let's calculate from the RegisterBlock offsets.
// Actually from the PAC RegisterBlock layout:
//   pidrA at offset 0, then each port block = 0x10
//   After port H block at 0x50: potrh at offset 0x5C, then _reserved36: [u8; 0x0396]
//   0x5C + 2 (potrh size) + 0x0396 = 0x3F4 → pspcr
//   0x3F4 + 2 + 2(pad) + 2(pccr) + 2(pinaer) + 2(pwpr) + 2(pad) = 0x3F4 + 12 = 0x400
//   So PCR registers start at PORT_BASE + 0x400
const PCR_BASE: usize = PORT_BASE + 0x400;
// Each pin has a PCR (u16) + PFSR (u16) = 4 bytes per pin
// Layout: PCRA0, PFSRA0, PCRA1, PFSRA1, ... per port, then next port
const PCR_STRIDE: usize = 4; // per pin: PCR(2) + PFSR(2)
const PINS_PER_PORT: usize = 16;
const PORT_STRIDE: usize = PCR_STRIDE * PINS_PER_PORT; // 64 bytes per port

// PWPR register for GPIO unlock/lock
// From RegisterBlock: after pinaer, before pcr area
const PWPR_OFFSET: usize = PORT_BASE + 0x3FC;

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Port {
    A = 0,
    B = 1,
    C = 2,
    D = 3,
    E = 4,
    H = 5,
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
    unsafe {
        core::ptr::write_volatile(PWPR_OFFSET as *mut u16, 0xA501);
    }
}

/// Lock GPIO registers.
pub fn gpio_lock() {
    unsafe {
        core::ptr::write_volatile(PWPR_OFFSET as *mut u16, 0xA500);
    }
}

#[allow(dead_code)]
pub(crate) fn gpio_unlock_raw() {
    gpio_unlock();
}

#[allow(dead_code)]
pub(crate) fn gpio_lock_raw() {
    gpio_lock();
}

fn port_data_offset(port: Port) -> usize {
    match port {
        Port::A => PORT_A_OFFSET,
        Port::B => PORT_B_OFFSET,
        Port::C => PORT_C_OFFSET,
        Port::D => PORT_D_OFFSET,
        Port::E => PORT_E_OFFSET,
        Port::H => PORT_H_OFFSET,
    }
}

fn pcr_addr(port: Port, pin: u8) -> *mut u16 {
    let port_idx = match port {
        Port::A => 0,
        Port::B => 1,
        Port::C => 2,
        Port::D => 3,
        Port::E => 4,
        Port::H => 5,
    };
    (PCR_BASE + port_idx * PORT_STRIDE + pin as usize * PCR_STRIDE) as *mut u16
}

fn pfsr_addr(port: Port, pin: u8) -> *mut u16 {
    (pcr_addr(port, pin) as usize + 2) as *mut u16
}

fn pidr_addr(port: Port) -> *const u16 {
    (PORT_BASE + port_data_offset(port)) as *const u16
}

fn podr_addr(port: Port) -> *mut u16 {
    (PORT_BASE + port_data_offset(port) + 0x04) as *mut u16
}

fn posr_addr(port: Port) -> *mut u16 {
    (PORT_BASE + port_data_offset(port) + 0x08) as *mut u16
}

fn porr_addr(port: Port) -> *mut u16 {
    (PORT_BASE + port_data_offset(port) + 0x0A) as *mut u16
}

#[allow(dead_code)]
fn poer_addr(port: Port) -> *mut u16 {
    (PORT_BASE + port_data_offset(port) + 0x06) as *mut u16
}

/// Configure a pin's mode, pull, output type, and alternate function.
pub fn configure_pin(port: Port, pin: u8, mode: Mode, pull: Pull, otype: OutputType) {
    gpio_unlock();

    unsafe {
        let pcr = pcr_addr(port, pin);
        let pfsr = pfsr_addr(port, pin);
        let mut pcr_val: u16 = core::ptr::read_volatile(pcr);

        // POUTE (bit 1): output enable
        // NOD (bit 2): open drain
        // PUU (bit 6): pull-up
        // DDIS (bit 15): digital disable (for analog)

        match mode {
            Mode::Input => {
                pcr_val &= !(1 << 1); // POUTE=0, not output
                pcr_val &= !(1 << 15); // DDIS=0, digital enabled
            }
            Mode::Output => {
                pcr_val |= 1 << 1; // POUTE=1, output enabled
                pcr_val &= !(1 << 15); // DDIS=0
            }
            Mode::Analog => {
                pcr_val &= !(1 << 1); // POUTE=0
                pcr_val |= 1 << 15; // DDIS=1, digital disabled
            }
            Mode::Alternate(af) => {
                pcr_val |= 1 << 1; // POUTE=1
                pcr_val &= !(1 << 15); // DDIS=0

                // Set PFSR: FSEL[5:0] = af, BFE (bit 8) = 1
                let pfsr_val = (af as u16 & 0x3F) | (1 << 8);
                core::ptr::write_volatile(pfsr, pfsr_val);
            }
        }

        // Open drain
        match otype {
            OutputType::OpenDrain => pcr_val |= 1 << 2,
            OutputType::PushPull => pcr_val &= !(1 << 2),
        }

        // Pull-up
        match pull {
            Pull::Up => pcr_val |= 1 << 6,
            Pull::None => pcr_val &= !(1 << 6),
        }

        core::ptr::write_volatile(pcr, pcr_val);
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
        let pidr = unsafe { core::ptr::read_volatile(pidr_addr(self.pin.port())) };
        (pidr >> self.pin.pin()) & 1 != 0
    }

    pub fn is_low(&self) -> bool {
        !self.is_high()
    }

    pub fn set_high(&mut self) {
        unsafe {
            core::ptr::write_volatile(posr_addr(self.pin.port()), 1 << self.pin.pin());
        }
    }

    pub fn set_low(&mut self) {
        unsafe {
            core::ptr::write_volatile(porr_addr(self.pin.port()), 1 << self.pin.pin());
        }
    }

    pub fn set_level(&mut self, level: Level) {
        match level {
            Level::High => self.set_high(),
            Level::Low => self.set_low(),
        }
    }

    pub fn get_output_level(&self) -> Level {
        let podr = unsafe { core::ptr::read_volatile(podr_addr(self.pin.port()) as *const u16) };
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
