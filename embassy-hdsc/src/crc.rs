use core::marker::PhantomData;

use embassy_hal_internal::Peri;

use crate::rcc;

// CRC base: 0x4000_8C00
const CRC_BASE: usize = 0x4000_8C00;

const CR_OFFSET: usize = 0x00;
const RESLT_OFFSET: usize = 0x04;
const DAT0_OFFSET: usize = 0x80;

// CR bits
const CR_CRC_SEL: u32 = 1 << 1;
const CR_REFIN: u32 = 1 << 2;
const CR_REFOUT: u32 = 1 << 3;
const CR_XOROUT: u32 = 1 << 4;

// CRC-32 init value
const CRC32_INIT: u32 = 0xFFFF_FFFF;

// CRC-16 init value
const CRC16_INIT: u32 = 0xFFFF;

/// CRC Hardware Accelerator driver.
///
/// Supports CRC-32 and CRC-16 computation using the HC32F460 dedicated
/// CRC peripheral.
pub struct Crc<'d> {
    _phantom: PhantomData<&'d ()>,
}

impl<'d> Crc<'d> {
    pub fn new(_crc: Peri<'d, crate::chips::hc32f460::peripherals::CRC>) -> Self {
        // CRC is on FCG0 bit 23
        rcc::enable_peripheral(0, 1 << 23);
        Self { _phantom: PhantomData }
    }

    /// Calculate CRC-32 over a byte buffer.
    ///
    /// Uses the standard CRC-32 parameters: poly=0x04C11DB7,
    /// init=0xFFFFFFFF, refin=true, refout=true, xorout=true.
    pub fn calculate_crc32(&self, data: &[u8]) -> u32 {
        unsafe {
            let cr = (CRC_BASE + CR_OFFSET) as *mut u32;
            core::ptr::write_volatile(cr, CR_CRC_SEL | CR_REFIN | CR_REFOUT | CR_XOROUT);

            let reslt = (CRC_BASE + RESLT_OFFSET) as *mut u32;
            core::ptr::write_volatile(reslt, CRC32_INIT);

            let dat0 = (CRC_BASE + DAT0_OFFSET) as *mut u32;

            // Feed full 32-bit words
            let mut i = 0;
            while i + 4 <= data.len() {
                let word = u32::from_le_bytes([data[i], data[i + 1], data[i + 2], data[i + 3]]);
                core::ptr::write_volatile(dat0, word);
                i += 4;
            }

            // Feed remaining bytes one at a time via byte-wide writes
            let dat0_byte = dat0 as *mut u8;
            while i < data.len() {
                core::ptr::write_volatile(dat0_byte, data[i]);
                i += 1;
            }

            core::ptr::read_volatile(reslt)
        }
    }

    /// Calculate CRC-16 (CCITT) over a byte buffer.
    ///
    /// Uses parameters: poly=0x8005, init=0xFFFF, refin=true,
    /// refout=true, xorout=false.
    pub fn calculate_crc16(&self, data: &[u8]) -> u16 {
        unsafe {
            let cr = (CRC_BASE + CR_OFFSET) as *mut u32;
            core::ptr::write_volatile(cr, CR_REFIN | CR_REFOUT);

            let reslt = (CRC_BASE + RESLT_OFFSET) as *mut u32;
            core::ptr::write_volatile(reslt, CRC16_INIT);

            let dat0 = (CRC_BASE + DAT0_OFFSET) as *mut u32;

            let mut i = 0;
            while i + 4 <= data.len() {
                let word = u32::from_le_bytes([data[i], data[i + 1], data[i + 2], data[i + 3]]);
                core::ptr::write_volatile(dat0, word);
                i += 4;
            }

            let dat0_byte = dat0 as *mut u8;
            while i < data.len() {
                core::ptr::write_volatile(dat0_byte, data[i]);
                i += 1;
            }

            (core::ptr::read_volatile(reslt) & 0xFFFF) as u16
        }
    }
}
