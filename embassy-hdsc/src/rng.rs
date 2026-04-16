use core::marker::PhantomData;

use embassy_hal_internal::Peri;

use crate::rcc;

// TRNG base: 0x4004_1000
const TRNG_BASE: usize = 0x4004_1000;

const CR_OFFSET: usize = 0x00;
const MR_OFFSET: usize = 0x04;
const DR0_OFFSET: usize = 0x0C;
const DR1_OFFSET: usize = 0x10;

// CR bits
const CR_EN: u32 = 1 << 0;
const CR_RUN: u32 = 1 << 1;

/// True Random Number Generator driver.
///
/// Uses the HC32F460 TRNG peripheral which generates random numbers
/// from a physical noise source.
pub struct Rng<'d> {
    _phantom: PhantomData<&'d ()>,
}

impl<'d> Rng<'d> {
    pub fn new(_rng: Peri<'d, crate::chips::hc32f460::peripherals::RNG>) -> Self {
        // TRNG is on FCG0 bit 22
        rcc::enable_peripheral(0, 1 << 22);

        let rng = Self { _phantom: PhantomData };

        // Configure mode register: load new init value each time (LOAD=1),
        // shift count = 256 (CNT=3)
        unsafe {
            let mr = TRNG_BASE + MR_OFFSET;
            core::ptr::write_volatile(mr as *mut u32, (3 << 2) | 1);
        }

        // Enable the TRNG
        unsafe {
            let cr = TRNG_BASE + CR_OFFSET;
            core::ptr::write_volatile(cr as *mut u32, CR_EN);
        }

        rng
    }

    /// Generate a random u32. Blocks until generation completes.
    pub fn random_u32(&self) -> u32 {
        self.start_generation();
        self.wait_complete();
        self.read_dr0()
    }

    /// Generate a random u64. Blocks until generation completes.
    pub fn random_u64(&self) -> u64 {
        self.start_generation();
        self.wait_complete();
        let lo = self.read_dr0() as u64;
        let hi = self.read_dr1() as u64;
        (hi << 32) | lo
    }

    /// Fill a byte buffer with random data.
    pub fn fill_bytes(&self, buf: &mut [u8]) {
        let mut offset = 0;
        while offset < buf.len() {
            let word = self.random_u32();
            let bytes = word.to_le_bytes();
            let remaining = buf.len() - offset;
            let copy_len = remaining.min(4);
            buf[offset..offset + copy_len].copy_from_slice(&bytes[..copy_len]);
            offset += copy_len;
        }
    }

    fn start_generation(&self) {
        unsafe {
            let cr = (TRNG_BASE + CR_OFFSET) as *mut u32;
            core::ptr::write_volatile(cr, CR_EN | CR_RUN);
        }
    }

    fn wait_complete(&self) {
        unsafe {
            let cr = (TRNG_BASE + CR_OFFSET) as *const u32;
            while core::ptr::read_volatile(cr) & CR_RUN != 0 {}
        }
    }

    fn read_dr0(&self) -> u32 {
        unsafe { core::ptr::read_volatile((TRNG_BASE + DR0_OFFSET) as *const u32) }
    }

    fn read_dr1(&self) -> u32 {
        unsafe { core::ptr::read_volatile((TRNG_BASE + DR1_OFFSET) as *const u32) }
    }
}

impl Drop for Rng<'_> {
    fn drop(&mut self) {
        unsafe {
            let cr = (TRNG_BASE + CR_OFFSET) as *mut u32;
            core::ptr::write_volatile(cr, 0);
        }
    }
}
