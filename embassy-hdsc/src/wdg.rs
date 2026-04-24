use core::marker::PhantomData;

use embassy_hal_internal::Peri;

// WDT base: 0x4004_9000
// SWDT base: 0x4004_9400

const WDT_BASE: usize = 0x4004_9000;
const SWDT_BASE: usize = 0x4004_9400;

// WDT register offsets
const WDT_SR_OFFSET: usize = 0x04;
const WDT_RR_OFFSET: usize = 0x08;

// SWDT register offsets (no CR — configured via ICG)
const SWDT_SR_OFFSET: usize = 0x04;
const SWDT_RR_OFFSET: usize = 0x08;

// Refresh key sequence
const REFRESH_KEY_START: u16 = 0x0123;
const REFRESH_KEY_END: u16 = 0x3210;

// SR flags
const SR_UDF: u32 = 1 << 16;
const SR_REF: u32 = 1 << 17;

/// Refresh both watchdog timers (WDT + SWDT) without requiring peripheral
/// ownership.
///
/// This is the fast-path, panic-handler-safe variant of [`Wdt::feed`] /
/// [`Swdt::feed`] — it bit-bangs the same key sequence directly at the
/// known `RR` register addresses, so it is callable from contexts where
/// the `Peri<_>` handles are not available (panic / HardFault handlers,
/// early `main` before `embassy_hdsc::init()` returns, tight flash
/// drain-loops inside the deferred logger, …).
///
/// When the watchdogs are left disabled in the ICG option bytes the
/// writes are harmless: the peripherals simply ignore the refresh
/// sequence.
///
/// Both writes per timer are 32-bit (the RR registers accept either
/// width on this part) and ordered via `write_volatile`, so there is no
/// need for an explicit `dsb`.
#[inline]
pub fn feed_raw() {
    unsafe {
        let wdt_rr = (WDT_BASE + WDT_RR_OFFSET) as *mut u32;
        let swdt_rr = (SWDT_BASE + SWDT_RR_OFFSET) as *mut u32;
        core::ptr::write_volatile(wdt_rr, REFRESH_KEY_START as u32);
        core::ptr::write_volatile(wdt_rr, REFRESH_KEY_END as u32);
        core::ptr::write_volatile(swdt_rr, REFRESH_KEY_START as u32);
        core::ptr::write_volatile(swdt_rr, REFRESH_KEY_END as u32);
    }
}

/// Hardware Watchdog Timer.
///
/// On HC32F460, WDT configuration (period, clock, window) is set via ICG
/// registers at flash offset 0x400. This driver only provides runtime
/// refresh (feed) and status query.
pub struct Wdt<'d> {
    _phantom: PhantomData<&'d ()>,
}

impl<'d> Wdt<'d> {
    pub fn new(_wdt: Peri<'d, crate::chips::hc32f460::peripherals::WDT>) -> Self {
        Self { _phantom: PhantomData }
    }

    /// Feed (refresh) the watchdog. Must be called within the allowed
    /// window to prevent a reset.
    pub fn feed(&self) {
        unsafe {
            let rr = (WDT_BASE + WDT_RR_OFFSET) as *mut u32;
            core::ptr::write_volatile(rr, REFRESH_KEY_START as u32);
            core::ptr::write_volatile(rr, REFRESH_KEY_END as u32);
        }
    }

    /// Read the current WDT down-counter value.
    pub fn counter(&self) -> u16 {
        unsafe {
            let sr = (WDT_BASE + WDT_SR_OFFSET) as *const u32;
            (core::ptr::read_volatile(sr) & 0xFFFF) as u16
        }
    }

    /// Returns true if an underflow (timeout) has occurred.
    pub fn underflow_flag(&self) -> bool {
        unsafe {
            let sr = (WDT_BASE + WDT_SR_OFFSET) as *const u32;
            core::ptr::read_volatile(sr) & SR_UDF != 0
        }
    }

    /// Returns true if a refresh error (outside allowed window) occurred.
    pub fn refresh_error_flag(&self) -> bool {
        unsafe {
            let sr = (WDT_BASE + WDT_SR_OFFSET) as *const u32;
            core::ptr::read_volatile(sr) & SR_REF != 0
        }
    }

    /// Clear underflow and refresh error flags.
    pub fn clear_flags(&self) {
        unsafe {
            let sr = (WDT_BASE + WDT_SR_OFFSET) as *mut u32;
            let val = core::ptr::read_volatile(sr);
            core::ptr::write_volatile(sr, val & !(SR_UDF | SR_REF));
        }
    }
}

/// Special Watchdog Timer (independent clock domain).
///
/// SWDT is configured entirely via ICG. This driver only refreshes it.
pub struct Swdt<'d> {
    _phantom: PhantomData<&'d ()>,
}

impl<'d> Swdt<'d> {
    pub fn new(_swdt: Peri<'d, crate::chips::hc32f460::peripherals::SWDT>) -> Self {
        Self { _phantom: PhantomData }
    }

    /// Feed (refresh) the special watchdog.
    pub fn feed(&self) {
        unsafe {
            let rr = (SWDT_BASE + SWDT_RR_OFFSET) as *mut u32;
            core::ptr::write_volatile(rr, REFRESH_KEY_START as u32);
            core::ptr::write_volatile(rr, REFRESH_KEY_END as u32);
        }
    }

    /// Read the current SWDT down-counter value.
    pub fn counter(&self) -> u16 {
        unsafe {
            let sr = (SWDT_BASE + SWDT_SR_OFFSET) as *const u32;
            (core::ptr::read_volatile(sr) & 0xFFFF) as u16
        }
    }

    /// Returns true if an underflow (timeout) has occurred.
    pub fn underflow_flag(&self) -> bool {
        unsafe {
            let sr = (SWDT_BASE + SWDT_SR_OFFSET) as *const u32;
            core::ptr::read_volatile(sr) & SR_UDF != 0
        }
    }

    /// Returns true if a refresh error occurred.
    pub fn refresh_error_flag(&self) -> bool {
        unsafe {
            let sr = (SWDT_BASE + SWDT_SR_OFFSET) as *const u32;
            core::ptr::read_volatile(sr) & SR_REF != 0
        }
    }

    /// Clear underflow and refresh error flags.
    pub fn clear_flags(&self) {
        unsafe {
            let sr = (SWDT_BASE + SWDT_SR_OFFSET) as *mut u32;
            let val = core::ptr::read_volatile(sr);
            core::ptr::write_volatile(sr, val & !(SR_UDF | SR_REF));
        }
    }
}
