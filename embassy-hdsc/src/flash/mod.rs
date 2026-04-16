use core::marker::PhantomData;

use embassy_hal_internal::Peri;

pub const FLASH_BASE: u32 = 0x0000_0000;
pub const FLASH_SIZE: u32 = 512 * 1024;
pub const SECTOR_SIZE: u32 = 8192;
pub const WRITE_SIZE: u32 = 4;

const EFM_BASE: usize = 0x4001_0400;
const FAPRT_OFFSET: usize = 0x00;
const FWMC_OFFSET: usize = 0x0C;
const FSR_OFFSET: usize = 0x10;
const FSCLR_OFFSET: usize = 0x14;

// FWMC modes: PEMODE (bit 0) | PEMOD (bits 4:6)
const FWMC_SINGLE_PROGRAM: u32 = (1 << 0) | (0b001 << 4);
const FWMC_SECTOR_ERASE: u32 = (1 << 0) | (0b011 << 4);
const FWMC_READ_ONLY: u32 = 0;

// FSR bits
const FSR_RDY: u32 = 1 << 8;
const FSR_PEWERR: u32 = 1 << 0;
const FSR_PEPRTERR: u32 = 1 << 1;
const FSR_PGMISMTCH: u32 = 1 << 3;
const FSR_COLERR: u32 = 1 << 5;

// FSCLR bits
const FSCLR_ALL_ERRORS: u32 = (1 << 0) | (1 << 1) | (1 << 2) | (1 << 3) | (1 << 4) | (1 << 5);

#[derive(Debug)]
pub enum FlashError {
    WriteError,
    ProtectionError,
    MismatchError,
    Collision,
    OutOfBounds,
    NotAligned,
}

impl embedded_storage::nor_flash::NorFlashError for FlashError {
    fn kind(&self) -> embedded_storage::nor_flash::NorFlashErrorKind {
        match self {
            FlashError::NotAligned => embedded_storage::nor_flash::NorFlashErrorKind::NotAligned,
            FlashError::OutOfBounds => embedded_storage::nor_flash::NorFlashErrorKind::OutOfBounds,
            _ => embedded_storage::nor_flash::NorFlashErrorKind::Other,
        }
    }
}

pub struct Flash<'d> {
    _phantom: PhantomData<&'d ()>,
}

impl<'d> Flash<'d> {
    pub fn new(_flash: Peri<'d, crate::chips::hc32f460::peripherals::FLASH>) -> Self {
        Self {
            _phantom: PhantomData,
        }
    }

    fn unlock(&self) {
        let faprt = (EFM_BASE + FAPRT_OFFSET) as *mut u16;
        unsafe {
            core::ptr::write_volatile(faprt, 0x0123);
            core::ptr::write_volatile(faprt, 0x3210);
        }
    }

    fn lock(&self) {
        let faprt = (EFM_BASE + FAPRT_OFFSET) as *mut u16;
        unsafe {
            core::ptr::write_volatile(faprt, 0x0000);
        }
    }

    fn set_mode(&self, mode: u32) {
        let fwmc = (EFM_BASE + FWMC_OFFSET) as *mut u32;
        unsafe {
            core::ptr::write_volatile(fwmc, mode);
        }
    }

    fn wait_ready(&self) -> Result<(), FlashError> {
        let fsr = (EFM_BASE + FSR_OFFSET) as *const u32;
        loop {
            let val = unsafe { core::ptr::read_volatile(fsr) };
            if val & FSR_RDY != 0 {
                break;
            }
        }
        let fsr_val = unsafe { core::ptr::read_volatile(fsr) };
        let result = if fsr_val & FSR_PEWERR != 0 {
            Err(FlashError::WriteError)
        } else if fsr_val & FSR_PEPRTERR != 0 {
            Err(FlashError::ProtectionError)
        } else if fsr_val & FSR_PGMISMTCH != 0 {
            Err(FlashError::MismatchError)
        } else if fsr_val & FSR_COLERR != 0 {
            Err(FlashError::Collision)
        } else {
            Ok(())
        };

        let fsclr = (EFM_BASE + FSCLR_OFFSET) as *mut u32;
        unsafe {
            core::ptr::write_volatile(fsclr, FSCLR_ALL_ERRORS);
        }
        result
    }

    pub fn blocking_read(&mut self, offset: u32, buf: &mut [u8]) -> Result<(), FlashError> {
        if offset + buf.len() as u32 > FLASH_SIZE {
            return Err(FlashError::OutOfBounds);
        }
        let src = (FLASH_BASE + offset) as *const u8;
        for (i, byte) in buf.iter_mut().enumerate() {
            *byte = unsafe { core::ptr::read_volatile(src.add(i)) };
        }
        Ok(())
    }

    pub fn blocking_erase(&mut self, from: u32, to: u32) -> Result<(), FlashError> {
        if from % SECTOR_SIZE != 0 || to % SECTOR_SIZE != 0 {
            return Err(FlashError::NotAligned);
        }
        if to > FLASH_SIZE {
            return Err(FlashError::OutOfBounds);
        }

        self.unlock();
        let mut addr = from;
        while addr < to {
            self.set_mode(FWMC_SECTOR_ERASE);
            // Trigger erase by writing to any address in the target sector
            let sector_addr = (FLASH_BASE + addr) as *mut u32;
            unsafe {
                core::ptr::write_volatile(sector_addr, 0x1);
            }
            self.wait_ready()?;
            self.set_mode(FWMC_READ_ONLY);
            addr += SECTOR_SIZE;
        }
        self.lock();
        Ok(())
    }

    pub fn blocking_write(&mut self, offset: u32, data: &[u8]) -> Result<(), FlashError> {
        if offset % WRITE_SIZE != 0 || data.len() as u32 % WRITE_SIZE != 0 {
            return Err(FlashError::NotAligned);
        }
        if offset + data.len() as u32 > FLASH_SIZE {
            return Err(FlashError::OutOfBounds);
        }

        self.unlock();
        self.set_mode(FWMC_SINGLE_PROGRAM);

        for (i, chunk) in data.chunks_exact(WRITE_SIZE as usize).enumerate() {
            let word = u32::from_le_bytes([chunk[0], chunk[1], chunk[2], chunk[3]]);
            let addr = (FLASH_BASE + offset + (i as u32 * WRITE_SIZE)) as *mut u32;
            unsafe {
                core::ptr::write_volatile(addr, word);
            }
            self.wait_ready()?;
        }

        self.set_mode(FWMC_READ_ONLY);
        self.lock();
        Ok(())
    }
}

impl embedded_storage::nor_flash::ErrorType for Flash<'_> {
    type Error = FlashError;
}

impl embedded_storage::nor_flash::ReadNorFlash for Flash<'_> {
    const READ_SIZE: usize = 1;

    fn read(&mut self, offset: u32, bytes: &mut [u8]) -> Result<(), Self::Error> {
        self.blocking_read(offset, bytes)
    }

    fn capacity(&self) -> usize {
        FLASH_SIZE as usize
    }
}

impl embedded_storage::nor_flash::NorFlash for Flash<'_> {
    const WRITE_SIZE: usize = WRITE_SIZE as usize;
    const ERASE_SIZE: usize = SECTOR_SIZE as usize;

    fn erase(&mut self, from: u32, to: u32) -> Result<(), Self::Error> {
        self.blocking_erase(from, to)
    }

    fn write(&mut self, offset: u32, bytes: &[u8]) -> Result<(), Self::Error> {
        self.blocking_write(offset, bytes)
    }
}
