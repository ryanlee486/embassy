use core::sync::atomic::{AtomicU32, Ordering};

use crate::pac;

// Default FCG values used during clock source switch (matches Zephyr LL)
const DEFAULT_FCG0: u32 = 0xFFFF_FAEE;
const DEFAULT_FCG1: u32 = 0xFFFF_FFFF;
const DEFAULT_FCG2: u32 = 0xFFFF_FFFF;
const DEFAULT_FCG3: u32 = 0xFFFF_FFFF;

const FCG_STABLE_DELAY: u32 = 0x200;

static SYSCLK_FREQ: AtomicU32 = AtomicU32::new(8_000_000);
static HCLK_FREQ: AtomicU32 = AtomicU32::new(8_000_000);
static PCLK0_FREQ: AtomicU32 = AtomicU32::new(8_000_000);
static PCLK1_FREQ: AtomicU32 = AtomicU32::new(8_000_000);
static PCLK2_FREQ: AtomicU32 = AtomicU32::new(8_000_000);
static PCLK3_FREQ: AtomicU32 = AtomicU32::new(8_000_000);
static PCLK4_FREQ: AtomicU32 = AtomicU32::new(8_000_000);
/// UPLL P-output frequency — drives I2S when `I2SxCKSEL = PLLxP` and
/// `CTRL.I2SPLLSEL = 1`. Defaults to 0 (UPLL disabled) until `init` runs.
static UPLL_P_FREQ: AtomicU32 = AtomicU32::new(0);

fn mstp() -> &'static pac::mstp::RegisterBlock {
    unsafe { &*pac::Mstp::ptr() }
}

fn sysreg() -> &'static pac::sysreg::RegisterBlock {
    unsafe { &*pac::Sysreg::ptr() }
}

fn efm() -> &'static pac::efm::RegisterBlock {
    unsafe { &*pac::Efm::ptr() }
}

fn sramc() -> &'static pac::sramc::RegisterBlock {
    unsafe { &*pac::Sramc::ptr() }
}

#[derive(Clone, Copy)]
pub enum SysclkSource {
    Hsi,
    Hse,
    Mpll,
}

/// Bus-clock prescaler. The divisor is `1 << variant`, so `Div1=÷1`, `Div2=÷2`,
/// … `Div64=÷64`. Each PCLK / HCLK / EXCLK domain is derived as
/// `SYSCLK / prescaler.divisor()`.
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

/// Main PLL configuration. Output frequencies are computed as
///   `MPLL_P = (HSE / m) * n / p`
///   `MPLL_Q = (HSE / m) * n / q`
///   `MPLL_R = (HSE / m) * n / r`
/// where MPLL_P is normally selected as the system clock source.
#[derive(Clone, Copy)]
pub struct PllConfig {
    pub m: u8,
    pub n: u8,
    pub p: u8,
    pub q: u8,
    pub r: u8,
}

/// Default MPLL: HSE 8 MHz × 48 / 1 / 2 → MPLL_P = **192 MHz** (also Q=R=192 MHz).
/// 192 MHz becomes SYSCLK when `sysclk_source = Mpll`.
///
/// Why 192 MHz instead of the chip's 200 MHz maximum?
/// -----------------------------------------------------------------------
/// `192_000_000 = 2^12 × 3 × 5^6`, so `PCLK1 = 96 MHz` divides *exactly*
/// by 1024 → TMRA1 at `CKDIV=/1024` produces **93 750 Hz with zero ppm
/// drift**, which is the zero-drift sub-100 kHz `embassy-time` tick we
/// want for long-running deadline scheduling.
///
/// At SYSCLK = 200 MHz the same chain gives `100M / 1024 = 97_656.25 Hz`,
/// a non-integer rate that accumulates 2.5 ppm drift — harmless for
/// MQTT, but trivially avoided by dropping just 4 % of CPU speed.
///
/// Bonus: with the fractional-divider formula from the UM §25.5 the
/// 115 200 baud error drops from ~0.03 % at 100 MHz PCLK1 to ~0.007 %
/// at 96 MHz PCLK1 (DI=93, DF=103).
///
/// VCO = `8 MHz × 48 / 1 = 384 MHz` sits comfortably in the
/// [240 MHz, 480 MHz] range required by UM §9.
///
/// Trade-offs:
///   * HCLK drops 200 → 192 MHz (4 % slower CPU).
///   * PCLK1 drops 100 → 96 MHz (USART/SPI/I2S/TimerA still under the
///     100 MHz spec ceiling).
///   * SPI1 with a 25 MHz request lands on MBR=/4 = 24 MHz (vs. 25 MHz
///     exactly at 100 MHz) — within 4 %, indistinguishable from noise
///     on the scope; W25Q80 is still happy well beyond that.
impl Default for PllConfig {
    fn default() -> Self {
        Self {
            m: 1,
            n: 48,
            p: 2,
            q: 2,
            r: 2,
        }
    }
}

/// USB / peripheral PLL configuration (same formula as `PllConfig`).
#[derive(Clone, Copy)]
pub struct UPllConfig {
    pub m: u8,
    pub n: u8,
    pub p: u8,
    pub q: u8,
    pub r: u8,
}

/// Default UPLL: HSE 8 MHz × 40 / 1 / 10 → UPLL_P = **32 MHz** (Q = R = 32 MHz).
/// Used as the USB clock source.
impl Default for UPllConfig {
    fn default() -> Self {
        Self {
            m: 1,
            n: 40,
            p: 10,
            q: 10,
            r: 10,
        }
    }
}

pub struct Config {
    pub hse_frequency: u32,
    pub mpll: Option<PllConfig>,
    pub upll: Option<UPllConfig>,
    pub sysclk_source: SysclkSource,
    pub hclk_prescaler: Prescaler,
    pub pclk0_prescaler: Prescaler,
    pub pclk1_prescaler: Prescaler,
    pub pclk2_prescaler: Prescaler,
    pub pclk3_prescaler: Prescaler,
    pub pclk4_prescaler: Prescaler,
    pub exclk_prescaler: Prescaler,
}

/// Hardcoded defaults matching the Zephyr HC32 clock driver for the HC32F460 C1 board.
/// Prescalers are intentionally hardcoded (not read from DTS), following the same
/// approach as `clock_control_hdsc_hc32.c`.
///
/// With these values, on top of the default MPLL (SYSCLK = 192 MHz):
///
/// | Domain | Prescaler | Frequency | Typical users                         |
/// |--------|-----------|-----------|---------------------------------------|
/// | SYSCLK | —         | 192 MHz   | core, MPLL_P                          |
/// | HCLK   | Div1      | 192 MHz   | AHB, Cortex-M4 core clock             |
/// | PCLK0  | Div1      | 192 MHz   | high-speed APB peripherals (Timer6)   |
/// | PCLK1  | Div2      | **96 MHz**| USART, SPI, I2S, Timer4/A, ADC PCLK   |
/// | PCLK2  | Div4      | 48 MHz    | ADC sample clock, CTC                 |
/// | PCLK3  | Div4      | 48 MHz    | I2C, GPIO, low-speed APB              |
/// | PCLK4  | Div2      | 96 MHz    | OTS, ADC trigger, USB FS sampling     |
/// | EXCLK  | Div2      | 96 MHz    | EBI, external bus interface           |
impl Default for Config {
    fn default() -> Self {
        Self {
            hse_frequency: 8_000_000,
            mpll: Some(PllConfig::default()),
            upll: Some(UPllConfig::default()),
            sysclk_source: SysclkSource::Mpll,
            // SYSCLK = MPLL_P = (8 MHz / 1) * 50 / 2 = 200 MHz
            hclk_prescaler: Prescaler::Div1,  // HCLK  = 200 MHz / 1 = 200 MHz
            pclk0_prescaler: Prescaler::Div1, // PCLK0 = 200 MHz / 1 = 200 MHz
            pclk1_prescaler: Prescaler::Div2, // PCLK1 = 192 MHz / 2 = 96 MHz
            pclk2_prescaler: Prescaler::Div4, // PCLK2 = 200 MHz / 4 = 50 MHz
            pclk3_prescaler: Prescaler::Div4, // PCLK3 = 200 MHz / 4 = 50 MHz
            pclk4_prescaler: Prescaler::Div2, // PCLK4 = 200 MHz / 2 = 100 MHz
            exclk_prescaler: Prescaler::Div2, // EXCLK = 200 MHz / 2 = 100 MHz
        }
    }
}

/// Unlock FCG0 for writing (the FCG0PC register controls write-protect).
unsafe fn fcg0_unlock() {
    mstp().fcg0pc().write(|w| unsafe { w.bits(0xA501) });
}

unsafe fn fcg0_lock() {
    mstp().fcg0pc().write(|w| unsafe { w.bits(0xA500) });
}

/// Unlock clock configuration registers (FPRC bit 0).
unsafe fn fprc_clock_unlock() {
    sysreg()
        .pwr_fprc()
        .modify(|r, w| unsafe { w.bits((r.bits() | 0x01) | 0xA500) });
}

unsafe fn fprc_clock_lock() {
    sysreg()
        .pwr_fprc()
        .modify(|r, w| unsafe { w.bits(0xA500 | (r.bits() & !0x01)) });
}

/// Unlock power configuration registers (FPRC bit 1).
unsafe fn fprc_power_unlock() {
    sysreg()
        .pwr_fprc()
        .modify(|r, w| unsafe { w.bits((r.bits() | 0x02) | 0xA500) });
}

unsafe fn fprc_power_lock() {
    sysreg()
        .pwr_fprc()
        .modify(|r, w| unsafe { w.bits(0xA500 | (r.bits() & !0x02)) });
}

unsafe fn clock_config_wait() {
    for _ in 0..FCG_STABLE_DELAY {
        core::arch::asm!("nop");
    }
}

/// Set flash latency based on system clock frequency.
unsafe fn set_flash_latency(sysclk_hz: u32) {
    let wait_cycles: u32 = match sysclk_hz {
        0..=24_000_000 => 0,
        24_000_001..=48_000_000 => 1,
        48_000_001..=72_000_000 => 2,
        72_000_001..=128_000_000 => 3,
        128_000_001..=168_000_000 => 4,
        _ => 5,
    };

    let e = efm();
    // EFM_FAPRT unlock sequence
    e.faprt().write(|w| unsafe { w.bits(0x0123) });
    e.faprt().write(|w| unsafe { w.bits(0x3210) });

    // FRMC: FLWT at bits [7:4], CACHE at bit 16
    e.frmc().modify(|r, w| unsafe {
        let val = (r.bits() & !(0xF << 4)) | (wait_cycles << 4) | (1 << 16);
        w.bits(val)
    });

    // Re-lock EFM
    e.faprt().write(|w| unsafe { w.bits(0x0000) });
}

/// Set SRAM wait cycles based on system clock frequency.
///
/// SRAM3 (ECC) always requires at least 1wait when used as stack space
/// per HC32F460 user manual section 8.1.
/// WTCR layout: [30:28] RetSRAM_WWT, [26:24] RetSRAM_RWT,
///   [22:20] SRAMH_WWT, [18:16] SRAMH_RWT,
///   [14:12] SRAM3_WWT, [10:8] SRAM3_RWT,
///   [6:4] SRAM12_WWT, [2:0] SRAM12_RWT
unsafe fn set_sram_wait(sysclk_hz: u32) {
    let s = sramc();
    s.wtpr().write(|w| unsafe { w.bits(0x77) });

    let wait_val: u32 = if sysclk_hz > 100_000_000 {
        0x01010101
    } else {
        // SRAM3 requires 1wait even at <=100MHz (ECC constraint).
        // SRAM3_RWT=1 at bits[10:8], SRAM3_WWT=1 at bits[14:12].
        (1 << 8) | (1 << 12)
    };
    s.wtcr().write(|w| unsafe { w.bits(wait_val) });

    s.wtpr().write(|w| unsafe { w.bits(0x76) });
}

/// Bring up the 28 KiB ECC-protected SRAM3 bank at
/// `0x2002_0000 .. 0x2002_6FFF`.
///
/// SRAM3 is the only ECC-protected RAM on this part. At reset both the
/// data and the ECC tag RAM are in undefined states, so any naive read
/// before the bank is primed traps through an unrecoverable ECC NMI
/// once `CKCR.ECCMOD != 00`. This routine powers the bank up, sets
/// wait states, **enables ECC correction first**, then zero-fills the
/// region — the specific order is essential (see below) — so callers
/// can freely opt statics into SRAM3 via
/// `#[link_section = ".sram3"]` (see the matching `SRAM3` region and
/// `.sram3 (NOLOAD)` output section declared in `build.rs`).
///
/// Sequence:
///
///   1. Clear `PWR_RAMPC0.RAMPDC2` so the SRAM3 bank is powered. Reset
///      default is 0, but a warm reset out of a prior `persist_off`
///      state can leave it powered down; the clear is defensive.
///   2. Program `SRAMC_WTCR.SRAM3_{RWT,WWT} = 1`. Reset default is 0
///      wait states, but SRAM3 requires 1 wait *even at 8 MHz HCLK*
///      because the ECC-tag pipeline costs one extra access cycle.
///      With 0-wait programmed the bus ACKs every store but the value
///      silently never lands in the array.
///   3. Program `CKCR.ECCMOD = 01` — **before** any zero-fill write.
///      Enabling ECC after the fill does NOT prime the tag RAM from
///      the fresh zero payload; it leaves the reset-garbage tags
///      intact. The very next read then runs 1-bit "correction"
///      between the stale tag and the fresh data and silently flips
///      bits in the data word. (Observed on the HC32F460: word
///      `0x2002_6A48` reads back as `0x0000_0001` even when the
///      zero-fill returned 0 one instruction earlier, and the next
///      access mutates the data to match.) With ECCMOD enabled first,
///      every subsequent 32-bit write updates both the data array
///      and a matching tag, so reads always see the data we wrote.
///   4. Zero-fill the entire 28 KiB region with 32-bit stores — 7168
///      stores, well inside the option-byte WDT window at either the
///      8 MHz reset-default HCLK or post-PLL 200 MHz.
///
/// `ECCOAD = 0` leaves 2-bit errors raising NMI; `PYOAD` stays at its
/// reset default (NMI for parity errors in the other SRAM banks).
///
/// The bounds are hard-coded chip literals rather than the
/// linker-provided `__sram3_{start,end}` symbols so the priming
/// always covers the full bank — an unused tail with un-primed ECC
/// tags would still trap later if a stray pointer or debugger tried
/// to read it.
pub(crate) unsafe fn init_sram3_ecc() {
    const SRAM3_START: *mut u32 = 0x2002_0000 as *mut u32;
    const SRAM3_END: *mut u32 = 0x2002_7000 as *mut u32;

    let s = sramc();

    // 1. Power the bank up (RAMPC0.RAMPDC2 = 0).
    fprc_power_unlock();
    sysreg().pwr_rampc0().modify(|_, w| w.rampdc2().bit(false));
    fprc_power_lock();

    // 2. Program SRAM3 to 1 wait state. Reset default is 0-wait and
    //    writes to SRAM3 are silently dropped at 0-wait because the
    //    ECC tag pipeline consumes an extra cycle. We only touch the
    //    SRAM3 fields here; `rcc::init → set_sram_wait` rewrites the
    //    full WTCR once the sysclk is known.
    s.wtpr().write(|w| w.bits(0x77));
    s.wtcr().modify(|r, w| {
        let kept = r.bits() & !((0x7 << 8) | (0x7 << 12));
        w.bits(kept | (1 << 8) | (1 << 12))
    });
    s.wtpr().write(|w| w.bits(0x76));

    // 3. Enable ECC correction BEFORE the zero-fill. Doing this after
    //    the fill leaves stale tags which then mutate the data on the
    //    first read; see the doc-comment above for the full story.
    s.ckpr().write(|w| w.bits(0x77));
    s.ckcr().modify(|r, w| {
        let cleared = r.bits() & !(0x3 << 24);
        w.bits(cleared | (0x1 << 24))
    });
    s.ckpr().write(|w| w.bits(0x76));

    // 4. Zero-fill, updating data and ECC tags atomically per word.
    let mut p = SRAM3_START;
    while p < SRAM3_END {
        core::ptr::write_volatile(p, 0);
        p = p.add(1);
    }
    core::sync::atomic::compiler_fence(core::sync::atomic::Ordering::SeqCst);
    cortex_m::asm::dsb();
}

/// Configure XTAL oscillator for external 8MHz crystal.
/// Matches Zephyr: ClkXtalModeOsc, ClkXtalLowDrv, highspeed=true
unsafe fn configure_xtal() {
    sysreg().cmu_xtalcfgr().write(|w| unsafe { w.bits(0xA0) });
}

/// Switch MCU to high-performance power mode.
/// Required when running at frequencies above ~80MHz.
unsafe fn switch_high_performance() {
    fprc_power_unlock();
    sysreg().pwr_pwrc2().write(|w| unsafe { w.bits(0xCF) });
    sysreg().pwr_mdswcr().write(|w| unsafe { w.bits(0x10) });
    fprc_power_lock();
}

/// Switch system clock source with FCG backup/restore.
unsafe fn set_system_clock_source(src: u8) {
    let sr = sysreg();
    let m = mstp();
    let current = sr.cmu_ckswr().read().bits() & 0x07;
    let need_fcg_dance = current == 0x05 || src == 0x05;

    let mut fcg_backup = [0u32; 4];
    if need_fcg_dance {
        fcg_backup[0] = m.fcg0().read().bits();
        fcg_backup[1] = m.fcg1().read().bits();
        fcg_backup[2] = m.fcg2().read().bits();
        fcg_backup[3] = m.fcg3().read().bits();

        fcg0_unlock();
        m.fcg0().write(|w| unsafe { w.bits(DEFAULT_FCG0) });
        m.fcg1().write(|w| unsafe { w.bits(DEFAULT_FCG1) });
        m.fcg2().write(|w| unsafe { w.bits(DEFAULT_FCG2) });
        m.fcg3().write(|w| unsafe { w.bits(DEFAULT_FCG3) });
        clock_config_wait();
        fcg0_lock();
    }

    sr.cmu_ckswr().write(|w| unsafe { w.bits(src) });
    clock_config_wait();

    if need_fcg_dance {
        fcg0_unlock();
        m.fcg0().write(|w| unsafe { w.bits(fcg_backup[0]) });
        m.fcg1().write(|w| unsafe { w.bits(fcg_backup[1]) });
        m.fcg2().write(|w| unsafe { w.bits(fcg_backup[2]) });
        m.fcg3().write(|w| unsafe { w.bits(fcg_backup[3]) });
        clock_config_wait();
        fcg0_lock();
    }
}

#[inline(never)]
#[allow(dead_code)]
pub(crate) unsafe fn dm(ch: u8) {
    let r = unsafe { &*pac::Usart1::ptr() };
    while !r.sr().read().txe().bit() {}
    r.dr().write(|w| unsafe { w.tdr().bits(ch as u16) });
}

/// Thin delegate to [`crate::wdg::feed_raw`] kept only so existing
/// call-sites in this module read naturally. All watchdog feeds —
/// early-init, fault handlers, runtime tasks — funnel through the one
/// public implementation in `wdg`.
#[inline(always)]
pub(crate) unsafe fn feed_wdt_raw() {
    crate::wdg::feed_raw();
}

fn compute_sysclk(config: &Config) -> u32 {
    match (&config.sysclk_source, &config.mpll) {
        (SysclkSource::Mpll, Some(pll)) => (config.hse_frequency / pll.m as u32) * pll.n as u32 / pll.p as u32,
        (SysclkSource::Hse, _) => config.hse_frequency,
        (SysclkSource::Hsi, _) => 16_000_000,
        (SysclkSource::Mpll, None) => config.hse_frequency,
    }
}

/// Initialize the clock system from scratch.
///
/// Follows the same sequence as Zephyr's clock_control_hdsc_hc32.c.
pub(crate) fn init(config: Config) {
    let sysclk = compute_sysclk(&config);

    unsafe {
        set_flash_latency(sysclk);
        set_sram_wait(sysclk);

        fprc_clock_unlock();

        let sr = sysreg();

        let scfgr: u32 = (config.pclk0_prescaler as u32) << 0
            | (config.pclk1_prescaler as u32) << 4
            | (config.pclk2_prescaler as u32) << 8
            | (config.pclk3_prescaler as u32) << 12
            | (config.pclk4_prescaler as u32) << 16
            | (config.exclk_prescaler as u32) << 20
            | (config.hclk_prescaler as u32) << 24;
        sr.cmu_scfgr().write(|w| w.bits(scfgr));
        clock_config_wait();

        configure_xtal();

        sr.cmu_xtalcr().write(|w| w.bits(0x00));
        while (sr.cmu_oscstbsr().read().bits() & 0x08) == 0 {}

        if let Some(pll) = config.mpll {
            let pllcfgr: u32 = ((pll.m as u32 - 1) << 0)
                | ((pll.n as u32 - 1) << 8)
                | ((pll.r as u32 - 1) << 20)
                | ((pll.q as u32 - 1) << 24)
                | ((pll.p as u32 - 1) << 28);
            sr.cmu_pllcfgr().write(|w| w.bits(pllcfgr));
            sr.cmu_pllcr().write(|w| w.bits(0x00));
            while (sr.cmu_oscstbsr().read().bits() & 0x20) == 0 {}
        }

        if let Some(upll) = config.upll {
            let upllcfgr: u32 = ((upll.m as u32 - 1) << 0)
                | ((upll.n as u32 - 1) << 8)
                | ((upll.r as u32 - 1) << 20)
                | ((upll.q as u32 - 1) << 24)
                | ((upll.p as u32 - 1) << 28);
            sr.cmu_upllcfgr().write(|w| w.bits(upllcfgr));
            sr.cmu_upllcr().write(|w| w.bits(0x00));
            while (sr.cmu_oscstbsr().read().bits() & 0x40) == 0 {}
        }

        feed_wdt_raw();
        sr.cmu_lrccr().modify(|r, w| w.bits(r.bits() & !0x01));
        for _ in 0..5u32 {
            core::arch::asm!("nop");
        }

        feed_wdt_raw();
        let current_src = sr.cmu_ckswr().read().bits() & 0x07;
        let ckswr_val: u8 = match config.sysclk_source {
            SysclkSource::Hsi => 0x00,
            SysclkSource::Hse => 0x03,
            SysclkSource::Mpll => 0x05,
        };

        if current_src != ckswr_val {
            switch_high_performance();
            set_system_clock_source(ckswr_val);
        }

        feed_wdt_raw();
        fprc_clock_lock();
        enable_peripheral(0, 1 << 17);

        // Enable Ret_SRAM (4KB at 0x200F_0000) by clearing FCG0 bit 10.
        // Default FCG0 has bit 10=1 (Ret_SRAM disabled).
        enable_peripheral(0, 1 << 10);
    }

    let hclk = sysclk / config.hclk_prescaler.divisor();
    SYSCLK_FREQ.store(sysclk, Ordering::Relaxed);
    HCLK_FREQ.store(hclk, Ordering::Relaxed);
    PCLK0_FREQ.store(sysclk / config.pclk0_prescaler.divisor(), Ordering::Relaxed);
    PCLK1_FREQ.store(sysclk / config.pclk1_prescaler.divisor(), Ordering::Relaxed);
    PCLK2_FREQ.store(sysclk / config.pclk2_prescaler.divisor(), Ordering::Relaxed);
    PCLK3_FREQ.store(sysclk / config.pclk3_prescaler.divisor(), Ordering::Relaxed);
    PCLK4_FREQ.store(sysclk / config.pclk4_prescaler.divisor(), Ordering::Relaxed);

    // Record UPLL P output if it was enabled so downstream drivers (I2S,
    // USB, …) can query it without duplicating the arithmetic.
    if let Some(upll) = config.upll {
        let upll_p = (config.hse_frequency / upll.m as u32) * upll.n as u32 / upll.p as u32;
        UPLL_P_FREQ.store(upll_p, Ordering::Relaxed);
    } else {
        UPLL_P_FREQ.store(0, Ordering::Relaxed);
    }
}

/// Enable a peripheral clock by clearing its bit in the specified FCG register.
/// `fcg_reg` is 0..3 for FCG0..FCG3.
pub fn enable_peripheral(fcg_reg: u32, bit_mask: u32) {
    let m = mstp();
    unsafe {
        match fcg_reg {
            0 => {
                fcg0_unlock();
                m.fcg0().modify(|r, w| w.bits(r.bits() & !bit_mask));
                fcg0_lock();
            }
            1 => {
                m.fcg1().modify(|r, w| w.bits(r.bits() & !bit_mask));
            }
            2 => {
                m.fcg2().modify(|r, w| w.bits(r.bits() & !bit_mask));
            }
            3 => {
                m.fcg3().modify(|r, w| w.bits(r.bits() & !bit_mask));
            }
            _ => core::panic!("invalid FCG register"),
        }
    }
}

/// Disable a peripheral clock by setting its bit in the specified FCG register.
pub fn disable_peripheral(fcg_reg: u32, bit_mask: u32) {
    let m = mstp();
    unsafe {
        match fcg_reg {
            0 => {
                fcg0_unlock();
                m.fcg0().modify(|r, w| w.bits(r.bits() | bit_mask));
                fcg0_lock();
            }
            1 => {
                m.fcg1().modify(|r, w| w.bits(r.bits() | bit_mask));
            }
            2 => {
                m.fcg2().modify(|r, w| w.bits(r.bits() | bit_mask));
            }
            3 => {
                m.fcg3().modify(|r, w| w.bits(r.bits() | bit_mask));
            }
            _ => core::panic!("invalid FCG register"),
        }
    }
}

/// System clock frequency in Hz. With `Config::default()` this is **200 MHz**
/// (MPLL_P from HSE 8 MHz × 50 / 1 / 2).
pub fn sysclk_freq() -> u32 {
    SYSCLK_FREQ.load(Ordering::Relaxed)
}

/// AHB / Cortex-M4 core clock in Hz. With `Config::default()` this is
/// **200 MHz** (SYSCLK / hclk_prescaler = 200 / 1).
pub fn hclk_freq() -> u32 {
    HCLK_FREQ.load(Ordering::Relaxed)
}

/// PCLK1 frequency in Hz — clocks USART, SPI, I2S, Timer4/A, ADC.
/// With `Config::default()` this is **100 MHz** (SYSCLK / 2).
pub fn pclk1_freq() -> u32 {
    PCLK1_FREQ.load(Ordering::Relaxed)
}

/// PCLK3 frequency in Hz — clocks I2C, GPIO, low-speed APB peripherals.
/// With `Config::default()` this is **50 MHz** (SYSCLK / 4).
pub fn pclk3_freq() -> u32 {
    PCLK3_FREQ.load(Ordering::Relaxed)
}

/// UPLL-P clock frequency in Hz — the primary I2S source clock (via
/// `CMU_I2SCKSEL = 0xB` and `CTRL.I2SPLLSEL = 1`). Returns `0` if UPLL was
/// left disabled in the `Config`. With `Config::default()` this is **32 MHz**
/// (HSE 8 MHz × 40 / 1 / 10).
pub fn upll_p_freq() -> u32 {
    UPLL_P_FREQ.load(Ordering::Relaxed)
}
