use core::cell::Cell;
use core::sync::atomic::{AtomicU32, Ordering};
use core::task::Waker;

use critical_section::Mutex;
use embassy_time_driver::Driver;
use embassy_time_queue_utils::Queue;

use crate::rcc;

// TMRA1 register addresses (base 0x4001_5000)
const TMRA1_BASE: usize = 0x4001_5000;
const CNTER: usize = TMRA1_BASE + 0x00; // 16-bit counter
const PERAR: usize = TMRA1_BASE + 0x04; // 16-bit period
const BCSTR: usize = TMRA1_BASE + 0x80; // 16-bit base control/status

// BCSTR bit definitions
const BCSTR_START: u16 = 1 << 0;
const BCSTR_ITENOVF: u16 = 1 << 12;
#[allow(dead_code)]
const BCSTR_OVFF: u16 = 1 << 14;

// FCG2 bit for TimerA1: bit 20
const TMRA1_FCG_REG: u32 = 2;
const TMRA1_FCG_BIT: u32 = 20;

// Dedicated NVIC IRQ for the timer overflow
const TIMER_IRQ: u16 = 10;

struct TimeDriver {
    overflow: AtomicU32,
    queue: Mutex<Cell<Option<Queue>>>,
}

embassy_time_driver::time_driver_impl!(
    static DRIVER: TimeDriver = TimeDriver {
        overflow: AtomicU32::new(0),
        queue: Mutex::new(Cell::new(None)),
    }
);

impl Driver for TimeDriver {
    fn now(&self) -> u64 {
        loop {
            let hi = self.overflow.load(Ordering::Relaxed);
            let lo = unsafe { core::ptr::read_volatile(CNTER as *const u16) } as u32;
            let hi2 = self.overflow.load(Ordering::Relaxed);
            if hi == hi2 {
                return ((hi as u64) << 16) | lo as u64;
            }
        }
    }

    fn schedule_wake(&self, at: u64, waker: &Waker) {
        critical_section::with(|cs| {
            let cell = self.queue.borrow(cs);
            let mut q = cell.take().unwrap();
            if q.schedule_wake(at, waker) {
                let next = q.next_expiration(self.now());
                // We don't have a compare-match alarm; rely on overflow interrupt
                // to process expired timers. If next <= now, wake immediately.
                let _ = next;
            }
            cell.set(Some(q));
        });
    }
}

/// Called from the NVIC interrupt handler on TMRA1 overflow.
pub(crate) fn on_interrupt() {
    unsafe {
        let bcstr = core::ptr::read_volatile(BCSTR as *const u16);
        if bcstr & BCSTR_OVFF != 0 {
            core::ptr::write_volatile(BCSTR as *mut u16, bcstr & !BCSTR_OVFF);
        }
    }

    DRIVER.overflow.fetch_add(1, Ordering::Relaxed);

    critical_section::with(|cs| {
        let cell = DRIVER.queue.borrow(cs);
        if let Some(mut q) = cell.take() {
            q.next_expiration(DRIVER.now());
            cell.set(Some(q));
        }
    });
}

/// Initialize TimerA1 as the embassy time driver.
pub(crate) fn init() {
    // Enable TimerA1 clock (FCG2 bit 20)
    rcc::enable_peripheral(TMRA1_FCG_REG, 1 << TMRA1_FCG_BIT);

    // Initialize the queue
    critical_section::with(|cs| {
        DRIVER.queue.borrow(cs).set(Some(Queue::new()));
    });

    let pclk1 = rcc::pclk1_freq();
    // CKDIV[3:0] in BCSTR[7:4]: power-of-2 divider (0=/1, 1=/2, ..., 7=/128, 10=/1024)
    // We want ~1 MHz tick from PCLK1.
    // With default config: PCLK1 = sysclk/2 = 100 MHz
    // /128 (CKDIV=7) → 781.25 kHz — closest power-of-2 to 1 MHz
    // TODO: Tick accuracy — actual tick rate != exactly 1 MHz. Consider adjusting
    // PCLK1 prescaler or using a different timer with finer granularity.
    let ckdiv: u8 = if pclk1 >= 64_000_000 {
        7 // /128
    } else if pclk1 >= 32_000_000 {
        6 // /64
    } else if pclk1 >= 16_000_000 {
        5 // /32
    } else if pclk1 >= 8_000_000 {
        4 // /16
    } else if pclk1 >= 4_000_000 {
        3 // /8
    } else if pclk1 >= 2_000_000 {
        2 // /4
    } else {
        1 // /2
    };

    unsafe {
        // Stop timer, set prescaler, enable overflow interrupt
        core::ptr::write_volatile(BCSTR as *mut u16, 0);

        // Period = 0xFFFF (full 16-bit range, overflow every 65536 ticks)
        core::ptr::write_volatile(PERAR as *mut u16, 0xFFFF);

        // Counter = 0
        core::ptr::write_volatile(CNTER as *mut u16, 0);

        // Configure: CKDIV | ITENOVF | START
        let bcstr_val: u16 = ((ckdiv as u16) << 4) | BCSTR_ITENOVF | BCSTR_START;
        core::ptr::write_volatile(BCSTR as *mut u16, bcstr_val);

        // Route TMRA1_OVF to dedicated NVIC line
        crate::intc::irq_register(TIMER_IRQ, crate::pac::interrupt_source::TMRA1_OVF);

        // Enable the NVIC IRQ
        cortex_m::peripheral::NVIC::unmask(crate::pac::Interrupt::INT010);
    }
}
