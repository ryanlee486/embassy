use core::sync::atomic::{AtomicU32, Ordering};

// SYSREG base: 0x4005_4000
const SYSREG_BASE: usize = 0x4005_4000;

// MSTP (FCG) base: 0x4004_8000
const MSTP_BASE: usize = 0x4004_8000;
const FCG0_OFFSET: usize = 0x00;
const FCG1_OFFSET: usize = 0x04;
const FCG2_OFFSET: usize = 0x08;
const FCG3_OFFSET: usize = 0x0C;
const FCG0PC_OFFSET: usize = 0x10;

// EFM base: 0x4001_0400
const EFM_BASE: usize = 0x4001_0400;

// Key offsets within SYSREG
const CMU_SCFGR: usize = SYSREG_BASE + 0x20;
const CMU_CKSWR: usize = SYSREG_BASE + 0x28;
const CMU_PLLCR: usize = SYSREG_BASE + 0x2A;
const CMU_XTALCR: usize = SYSREG_BASE + 0x32;
#[allow(dead_code)]
const CMU_HRCCR: usize = SYSREG_BASE + 0x36;
const CMU_OSCSTBSR: usize = SYSREG_BASE + 0x40;
const CMU_PLLCFGR: usize = SYSREG_BASE + 0x100;
const PWR_FPRC: usize = SYSREG_BASE + 0x3FC;

// SRAM controller base
const SRAMC_BASE: usize = 0x4005_0800;
const SRAMC_WTPR: usize = SRAMC_BASE + 0x04;
const SRAMC_WTCR: usize = SRAMC_BASE + 0x00;

static SYSCLK_FREQ: AtomicU32 = AtomicU32::new(8_000_000);
static HCLK_FREQ: AtomicU32 = AtomicU32::new(8_000_000);
static PCLK0_FREQ: AtomicU32 = AtomicU32::new(8_000_000);
static PCLK1_FREQ: AtomicU32 = AtomicU32::new(8_000_000);
static PCLK2_FREQ: AtomicU32 = AtomicU32::new(8_000_000);
static PCLK3_FREQ: AtomicU32 = AtomicU32::new(8_000_000);
static PCLK4_FREQ: AtomicU32 = AtomicU32::new(8_000_000);

#[derive(Clone, Copy)]
pub enum SysclkSource {
    Hsi,
    Hse,
    Mpll,
}

#[derive(Clone, Copy)]
pub enum Prescaler {
    Div1 = 0,
    Div2 = 1,
    Div4 = 2,
    Div8 = 3,
    Div16 = 4,
    Div32 = 5,
    Div64 = 6,
}

impl Prescaler {
    fn divisor(self) -> u32 {
        1 << (self as u32)
    }
}

#[derive(Clone, Copy)]
pub struct PllConfig {
    pub m: u8,
    pub n: u8,
    pub p: u8,
    pub q: u8,
    pub r: u8,
}

impl Default for PllConfig {
    fn default() -> Self {
        Self {
            m: 1,
            n: 50,
            p: 2,
            q: 2,
            r: 2,
        }
    }
}

pub struct Config {
    pub hse_frequency: u32,
    pub mpll: Option<PllConfig>,
    pub sysclk_source: SysclkSource,
    pub hclk_prescaler: Prescaler,
    pub pclk0_prescaler: Prescaler,
    pub pclk1_prescaler: Prescaler,
    pub pclk2_prescaler: Prescaler,
    pub pclk3_prescaler: Prescaler,
    pub pclk4_prescaler: Prescaler,
    pub exclk_prescaler: Prescaler,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            hse_frequency: 8_000_000,
            mpll: Some(PllConfig::default()),
            sysclk_source: SysclkSource::Mpll,
            hclk_prescaler: Prescaler::Div1,
            pclk0_prescaler: Prescaler::Div1,
            pclk1_prescaler: Prescaler::Div2,
            pclk2_prescaler: Prescaler::Div4,
            pclk3_prescaler: Prescaler::Div4,
            pclk4_prescaler: Prescaler::Div2,
            exclk_prescaler: Prescaler::Div2,
        }
    }
}

unsafe fn write_reg8(addr: usize, val: u8) {
    core::ptr::write_volatile(addr as *mut u8, val);
}

unsafe fn read_reg8(addr: usize) -> u8 {
    core::ptr::read_volatile(addr as *const u8)
}

unsafe fn write_reg16(addr: usize, val: u16) {
    core::ptr::write_volatile(addr as *mut u16, val);
}

unsafe fn write_reg32(addr: usize, val: u32) {
    core::ptr::write_volatile(addr as *mut u32, val);
}

unsafe fn read_reg32(addr: usize) -> u32 {
    core::ptr::read_volatile(addr as *const u32)
}

/// Unlock FCG0 for writing (the FCG0PC register controls write-protect).
unsafe fn fcg0_unlock() {
    write_reg16(MSTP_BASE + FCG0PC_OFFSET, 0xA501);
}

unsafe fn fcg0_lock() {
    write_reg16(MSTP_BASE + FCG0PC_OFFSET, 0xA500);
}

/// Unlock the PWR/CLK/FPRC write-protect register.
unsafe fn fprc_unlock() {
    let val = read_reg16(PWR_FPRC);
    write_reg16(PWR_FPRC, (val | 0x01) | 0xA500);
}

unsafe fn read_reg16(addr: usize) -> u16 {
    core::ptr::read_volatile(addr as *const u16)
}

/// Set flash latency based on system clock frequency.
/// EFM FRMC register: bits [3:0] = FLWT (flash wait cycles).
unsafe fn set_flash_latency(sysclk_hz: u32) {
    let wait_cycles: u32 = match sysclk_hz {
        0..=24_000_000 => 0,
        24_000_001..=48_000_000 => 1,
        48_000_001..=72_000_000 => 2,
        72_000_001..=128_000_000 => 3,
        128_000_001..=168_000_000 => 4,
        _ => 5,
    };

    // Unlock EFM registers: write 0x0123 then 0x3210 to FAPRT
    let faprt = EFM_BASE as *mut u16;
    core::ptr::write_volatile(faprt, 0x0123);
    core::ptr::write_volatile(faprt, 0x3210);

    // FRMC is at offset 0x08; set FLWT bits [3:0] and enable cache (DCACHE=bit4, ICACHE=bit5, PREFETCH=bit6)
    let frmc = (EFM_BASE + 0x08) as *mut u32;
    let val = core::ptr::read_volatile(frmc);
    let val = (val & !0xF) | wait_cycles;
    let val = val | (1 << 4) | (1 << 5) | (1 << 6);
    core::ptr::write_volatile(frmc, val);

    // Lock EFM registers: write anything other than the unlock sequence
    core::ptr::write_volatile(faprt, 0x0000);
}

/// Set SRAM wait cycles based on system clock frequency.
unsafe fn set_sram_wait(sysclk_hz: u32) {
    let wtpr = SRAMC_WTPR as *mut u32;
    let wtcr = SRAMC_WTCR as *mut u32;

    // Unlock SRAM write-protect
    core::ptr::write_volatile(wtpr, 0x77);

    let wait_val: u32 = if sysclk_hz > 100_000_000 {
        // SRAM_HS 1 wait, SRAM123/RET 1 wait (set all wait bits)
        0x01010101
    } else {
        0x00000000
    };
    core::ptr::write_volatile(wtcr, wait_val);

    // Lock SRAM
    core::ptr::write_volatile(wtpr, 0x76);
}

pub(crate) fn init(config: Config) {
    unsafe {
        // Unlock power/clock registers
        fprc_unlock();

        let pll_input = match config.sysclk_source {
            SysclkSource::Hse | SysclkSource::Mpll => config.hse_frequency,
            SysclkSource::Hsi => 16_000_000,
        };

        let mut sysclk = pll_input;

        // Enable HSE if needed
        if matches!(config.sysclk_source, SysclkSource::Hse | SysclkSource::Mpll) {
            write_reg8(CMU_XTALCR, 0x00); // XTALCR=0 → enable
                                          // Wait for HSE stable
            while (read_reg8(CMU_OSCSTBSR) & 0x08) == 0 {}
        }

        // Configure MPLL if needed
        if let Some(pll) = config.mpll {
            // Stop PLL first
            write_reg8(CMU_PLLCR, 0x01);

            let pllcfgr: u32 = ((pll.m as u32 - 1) << 0)
                | ((pll.n as u32 - 1) << 8)
                | ((pll.p as u32 - 1) << 20)
                | ((pll.q as u32 - 1) << 24)
                | ((pll.r as u32 - 1) << 28);
            write_reg32(CMU_PLLCFGR, pllcfgr);

            // Start PLL
            write_reg8(CMU_PLLCR, 0x00);
            // Wait for PLL lock
            while (read_reg8(CMU_OSCSTBSR) & 0x20) == 0 {}

            sysclk = (pll_input / pll.m as u32) * pll.n as u32 / pll.p as u32;
        }

        // Set flash latency and SRAM wait cycles before speeding up
        set_flash_latency(sysclk);
        set_sram_wait(sysclk);

        // Configure prescalers via CMU_SCFGR
        let scfgr: u32 = (config.pclk0_prescaler as u32) << 0
            | (config.pclk1_prescaler as u32) << 4
            | (config.pclk2_prescaler as u32) << 8
            | (config.pclk3_prescaler as u32) << 12
            | (config.pclk4_prescaler as u32) << 16
            | (config.exclk_prescaler as u32) << 20
            | (config.hclk_prescaler as u32) << 24;
        write_reg32(CMU_SCFGR, scfgr);

        // Switch clock source
        let ckswr_val: u8 = match config.sysclk_source {
            SysclkSource::Hsi => 0x00,
            SysclkSource::Hse => 0x01,
            SysclkSource::Mpll => 0x05,
        };
        write_reg8(CMU_CKSWR, ckswr_val);

        // Store computed frequencies
        let hclk = sysclk / config.hclk_prescaler.divisor();
        SYSCLK_FREQ.store(sysclk, Ordering::Relaxed);
        HCLK_FREQ.store(hclk, Ordering::Relaxed);
        PCLK0_FREQ.store(sysclk / config.pclk0_prescaler.divisor(), Ordering::Relaxed);
        PCLK1_FREQ.store(sysclk / config.pclk1_prescaler.divisor(), Ordering::Relaxed);
        PCLK2_FREQ.store(sysclk / config.pclk2_prescaler.divisor(), Ordering::Relaxed);
        PCLK3_FREQ.store(sysclk / config.pclk3_prescaler.divisor(), Ordering::Relaxed);
        PCLK4_FREQ.store(sysclk / config.pclk4_prescaler.divisor(), Ordering::Relaxed);
    }
}

/// Enable a peripheral clock by clearing its bit in the specified FCG register.
/// `fcg_reg` is 0..3 for FCG0..FCG3.
pub fn enable_peripheral(fcg_reg: u32, bit_mask: u32) {
    let addr = MSTP_BASE
        + match fcg_reg {
            0 => FCG0_OFFSET,
            1 => FCG1_OFFSET,
            2 => FCG2_OFFSET,
            3 => FCG3_OFFSET,
            _ => core::panic!("invalid FCG register"),
        };
    unsafe {
        if fcg_reg == 0 {
            fcg0_unlock();
        }
        let val = read_reg32(addr);
        write_reg32(addr, val & !bit_mask);
        if fcg_reg == 0 {
            fcg0_lock();
        }
    }
}

/// Disable a peripheral clock by setting its bit in the specified FCG register.
pub fn disable_peripheral(fcg_reg: u32, bit_mask: u32) {
    let addr = MSTP_BASE
        + match fcg_reg {
            0 => FCG0_OFFSET,
            1 => FCG1_OFFSET,
            2 => FCG2_OFFSET,
            3 => FCG3_OFFSET,
            _ => core::panic!("invalid FCG register"),
        };
    unsafe {
        if fcg_reg == 0 {
            fcg0_unlock();
        }
        let val = read_reg32(addr);
        write_reg32(addr, val | bit_mask);
        if fcg_reg == 0 {
            fcg0_lock();
        }
    }
}

pub fn sysclk_freq() -> u32 {
    SYSCLK_FREQ.load(Ordering::Relaxed)
}

pub fn hclk_freq() -> u32 {
    HCLK_FREQ.load(Ordering::Relaxed)
}

pub fn pclk1_freq() -> u32 {
    PCLK1_FREQ.load(Ordering::Relaxed)
}

pub fn pclk3_freq() -> u32 {
    PCLK3_FREQ.load(Ordering::Relaxed)
}
