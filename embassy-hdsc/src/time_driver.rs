use core::cell::{Cell, RefCell};
use core::sync::atomic::{compiler_fence, AtomicU32, Ordering};

use critical_section::CriticalSection;
use embassy_sync::blocking_mutex::raw::CriticalSectionRawMutex;
use embassy_sync::blocking_mutex::Mutex;
use embassy_time_driver::Driver;
use embassy_time_queue_utils::Queue;

use crate::pac::tmra1::RegisterBlock as TmraRegs;
use crate::pac::Tmra1;
use crate::rcc;

const TMRA1_FCG_REG: u32 = 2;
const TMRA1_FCG_BIT: u32 = 2;

const OVF_IRQ: u16 = 10;
const CMP_IRQ: u16 = 11;
const TMRA1_OVF_SRC: u32 = 256;
const TMRA1_CMP_SRC: u32 = 258;

#[inline(always)]
fn regs() -> &'static TmraRegs {
    unsafe { &*Tmra1::ptr() }
}

/// Compute a monotonic 64-bit timestamp from the 32-bit half-period counter
/// and the 16-bit hardware counter. The XOR trick eliminates races when the
/// counter wraps between reading `period` and reading `counter`.
fn calc_now(period: u32, counter: u16) -> u64 {
    ((period as u64) << 15) + ((counter as u32 ^ ((period & 1) << 15)) as u64)
}

struct AlarmState {
    timestamp: Cell<u64>,
}

unsafe impl Send for AlarmState {}

impl AlarmState {
    const fn new() -> Self {
        Self {
            timestamp: Cell::new(u64::MAX),
        }
    }
}

struct TimeDriver {
    period: AtomicU32,
    alarm: Mutex<CriticalSectionRawMutex, AlarmState>,
    queue: Mutex<CriticalSectionRawMutex, RefCell<Queue>>,
}

embassy_time_driver::time_driver_impl!(
    static DRIVER: TimeDriver = TimeDriver {
        period: AtomicU32::new(0),
        alarm: Mutex::new(AlarmState::new()),
        queue: Mutex::new(RefCell::new(Queue::new())),
    }
);

impl TimeDriver {
    fn next_period(&self) {
        let r = regs();

        let period = self.period.load(Ordering::Relaxed) + 1;
        self.period.store(period, Ordering::Relaxed);
        let t = (period as u64) << 15;

        critical_section::with(|cs| {
            let at = self.alarm.borrow(cs).timestamp.get();
            if at < t + 0xc000 {
                r.iconr().modify(|_, w| w.iten2().set_bit());
            }
        });
    }

    fn trigger_alarm(&self, cs: CriticalSection) {
        let mut next = self.queue.borrow(cs).borrow_mut().next_expiration(self.now());
        while !self.set_alarm(cs, next) {
            next = self.queue.borrow(cs).borrow_mut().next_expiration(self.now());
        }
    }

    fn set_alarm(&self, cs: CriticalSection, timestamp: u64) -> bool {
        let r = regs();
        self.alarm.borrow(cs).timestamp.set(timestamp);

        let t = self.now();
        if timestamp <= t {
            r.iconr().modify(|_, w| w.iten2().clear_bit());
            self.alarm.borrow(cs).timestamp.set(u64::MAX);
            return false;
        }

        r.cmpar2().write(|w| unsafe { w.bits(timestamp as u16) });

        let diff = timestamp - t;
        if diff < 0xc000 {
            r.iconr().modify(|_, w| w.iten2().set_bit());
        } else {
            r.iconr().modify(|_, w| w.iten2().clear_bit());
        }

        let t = self.now();
        if timestamp <= t {
            r.iconr().modify(|_, w| w.iten2().clear_bit());
            self.alarm.borrow(cs).timestamp.set(u64::MAX);
            return false;
        }

        true
    }
}

impl Driver for TimeDriver {
    fn now(&self) -> u64 {
        let period = self.period.load(Ordering::Relaxed);
        compiler_fence(Ordering::Acquire);
        let counter = regs().cnter().read().bits();
        calc_now(period, counter)
    }

    fn schedule_wake(&self, at: u64, waker: &core::task::Waker) {
        critical_section::with(|cs| {
            let mut queue = self.queue.borrow(cs).borrow_mut();

            if queue.schedule_wake(at, waker) {
                let mut next = queue.next_expiration(self.now());
                while !self.set_alarm(cs, next) {
                    next = queue.next_expiration(self.now());
                }
            }
        })
    }
}

pub(crate) fn on_interrupt() {
    let r = regs();
    let bcstr = r.bcstr().read();
    let stflr = r.stflr().read();
    let iconr = r.iconr().read();

    if bcstr.ovff().bit() {
        r.bcstr().modify(|_, w| w.ovff().clear_bit());
    }
    r.stflr().write(|w| unsafe { w.bits(0) });

    if bcstr.ovff().bit() {
        DRIVER.next_period();
    }

    if stflr.cmpf1().bit() {
        DRIVER.next_period();
    }

    if stflr.cmpf2().bit() && iconr.iten2().bit() {
        critical_section::with(|cs| {
            DRIVER.trigger_alarm(cs);
        });
    }
}

/// Initialize TimerA1 as the embassy time driver.
pub(crate) fn init() {
    rcc::enable_peripheral(TMRA1_FCG_REG, 1 << TMRA1_FCG_BIT);

    // TMRA1 CKDIV[3:0] can divide PCLK1 by {1, 2, 4, 8, 16, 32, 64,
    // 128, 256, 512, 1024} (HC32F460 UM Rev1.21 §21).  We want the
    // slowest usable rate so the OVF/CMP ISRs fire as rarely as
    // possible, but still fast enough to give us "good enough"
    // scheduling granularity for the embassy-time queue.
    //
    // With SYSCLK = 192 MHz → PCLK1 = 96 MHz the achievable tick
    // rates are:
    //
    //   CKDIV=10 (/1024):   93_750    Hz  ← chosen (tick-hz-93_750)
    //   CKDIV= 9 (/512):   187_500    Hz
    //   CKDIV= 8 (/256):   375_000    Hz
    //   CKDIV= 7 (/128):   750_000    Hz
    //
    // 93.750 kHz is an *integer* division of PCLK1 — zero drift,
    // unlike the 97_656.25 Hz we'd get at PCLK1 = 100 MHz / 1024.
    // Resolution is ~10.67 µs, still > 90× finer than the 1 ms steps
    // used by the AT / MQTT state machine.  OVF rate (32-bit counter)
    // is ~0.022 Hz so the OVF ISR load is negligible.
    //
    // Why SYSCLK=192 MHz?  `192_000_000 = 2^12 × 3 × 5^6`, so
    // `96 MHz / 2^n` stays an integer for all n ≤ 12.  See
    // `rcc::PllConfig::default` for the full justification (upshot:
    // CPU is only 4% slower than the 200 MHz max, and all PCLK
    // domains gain exact power-of-two divisibility).
    //
    // For pclk1 < 64 MHz we still walk the divider down so the
    // embassy-time tick rate configured at compile time (93_750 Hz)
    // remains achievable (or at least close to) at the reduced
    // bus clock.  This path is only exercised in RCC tests.
    let pclk1 = rcc::pclk1_freq();
    let ckdiv: u8 = if pclk1 >= 64_000_000 {
        10
    } else if pclk1 >= 32_000_000 {
        9
    } else if pclk1 >= 16_000_000 {
        8
    } else if pclk1 >= 8_000_000 {
        7
    } else if pclk1 >= 4_000_000 {
        6
    } else if pclk1 >= 2_000_000 {
        5
    } else {
        4
    };

    let r = regs();

    r.bcstr().write(|w| unsafe { w.bits(0) });
    r.perar().write(|w| unsafe { w.bits(0xFFFF) });
    r.cnter().write(|w| unsafe { w.bits(0) });

    r.cmpar1().write(|w| unsafe { w.bits(0x8000) });
    r.cmpar2().write(|w| unsafe { w.bits(0xFFFF) });
    r.cmpar3().write(|w| unsafe { w.bits(0xFFFF) });
    r.cmpar4().write(|w| unsafe { w.bits(0xFFFF) });
    r.cmpar5().write(|w| unsafe { w.bits(0xFFFF) });
    r.cmpar6().write(|w| unsafe { w.bits(0xFFFF) });
    r.cmpar7().write(|w| unsafe { w.bits(0xFFFF) });
    r.cmpar8().write(|w| unsafe { w.bits(0xFFFF) });

    r.stflr().write(|w| unsafe { w.bits(0) });
    r.iconr().write(|w| w.iten1().set_bit());

    r.bcstr().write(|w| unsafe {
        w.dir()
            .set_bit()
            .ckdiv()
            .bits(ckdiv)
            .itenovf()
            .set_bit()
            .start()
            .set_bit()
    });

    unsafe {
        crate::intc::irq_setup(OVF_IRQ, TMRA1_OVF_SRC, 0x10);
        crate::intc::irq_setup(CMP_IRQ, TMRA1_CMP_SRC, 0x10);
    }
}
