use core::future::poll_fn;
use core::sync::atomic::{AtomicBool, AtomicPtr, Ordering};
use core::task::Poll;

use embassy_sync::waitqueue::AtomicWaker;

use crate::pac;
use crate::pac::dma1::RegisterBlock as DmaRegs;
use crate::pac::interrupt_source;
use crate::rcc;

const DMA1_FCG_BIT: u32 = 14;
const DMA2_FCG_BIT: u32 = 15;

/// NVIC priority used for the DMA transfer-complete ISRs. Medium priority so
/// peripherals that block on DMA (SPI, USART, …) aren't starved by other
/// high-rate interrupts but still preempt lower-priority work.
///
/// Effective NVIC priority is the upper nibble of this byte (HC32F460
/// implements only 4 priority bits). `0x00` => level 0, the highest
/// priority in the system so audio/SPI DMA completion is never
/// blocked by USART RX or scan-LED work.
const DMA_IRQ_PRIORITY: u8 = 0x00;

/// INTC IRQ line numbers (0..127 SEL-range) used for each DMA TC source.
/// These are dedicated slots not claimed by any other driver in `DefaultIrqs`.
/// Layout:
///   DMA1_CH0 → INT040, DMA1_CH1 → INT041, DMA1_CH2 → INT042, DMA1_CH3 → INT043
///   DMA2_CH0 → INT044, DMA2_CH1 → INT045, DMA2_CH2 → INT046, DMA2_CH3 → INT047
const DMA_TC_IRQS: [u16; 8] = [40, 41, 42, 43, 44, 45, 46, 47];
const DMA_TC_SOURCES: [u32; 8] = [
    interrupt_source::DMA1_TC0,
    interrupt_source::DMA1_TC1,
    interrupt_source::DMA1_TC2,
    interrupt_source::DMA1_TC3,
    interrupt_source::DMA2_TC0,
    interrupt_source::DMA2_TC1,
    interrupt_source::DMA2_TC2,
    interrupt_source::DMA2_TC3,
];

/// Dedicated INTC lines for the DMA1_ERR / DMA2_ERR aggregate error
/// events (TRNERR[3:0] + REQERR[3:0]). Without these wired up, a bus
/// error on a DMA channel sets INTSTAT0[TRNERR_x], auto-clears CHEN,
/// and then the CPU just keeps running past the silent failure — the
/// next trigger never produces a transfer and downstream peripherals
/// (e.g. I2S FIFO) underrun forever, sometimes cascading into a
/// HardFault / CPU lockup reset. Routing the error event through INTC
/// makes the failure explicit (logged via `ERR_COUNT`) and lets us
/// clean up the channel gracefully.
const DMA_ERR_IRQS: [u16; 2] = [48, 49];
const DMA_ERR_SOURCES: [u32; 2] = [interrupt_source::DMA1_ERR, interrupt_source::DMA2_ERR];

pub(crate) static CHANNEL_WAKERS: [AtomicWaker; 8] = [const { AtomicWaker::new() }; 8];
pub(crate) static CHANNEL_COMPLETE: [AtomicBool; 8] = [const { AtomicBool::new(false) }; 8];

/// Per-channel error counters (TRNERR or REQERR). Incremented by the
/// DMA error ISR; read from application code for diagnostics.
pub static ERR_COUNT: [core::sync::atomic::AtomicU32; 8] = [const { core::sync::atomic::AtomicU32::new(0) }; 8];

/// Optional per-channel completion callback, invoked from the TC ISR **before**
/// the generic waker fires. Used by drivers that need to re-arm the next
/// DMA buffer with minimal latency (e.g. I2S gapless playback). Stored as a
/// raw pointer so we can atomically install/uninstall without requiring the
/// embassy-sync Mutex. A `null` pointer disables the callback.
pub type ChannelCallback = fn(usize);
pub(crate) static CHANNEL_CALLBACKS: [AtomicPtr<()>; 8] = [const { AtomicPtr::new(core::ptr::null_mut()) }; 8];

/// Install a completion callback for a DMA channel. Passing `None` removes
/// any previously installed callback. The callback runs in the channel's TC
/// ISR context, so it must be short and must not call async/blocking APIs.
pub unsafe fn set_channel_callback(global_ch: usize, cb: Option<ChannelCallback>) {
    let ptr = match cb {
        Some(f) => f as *const () as *mut (),
        None => core::ptr::null_mut(),
    };
    CHANNEL_CALLBACKS[global_ch].store(ptr, Ordering::Release);
}

fn dma1() -> &'static DmaRegs {
    unsafe { &*pac::Dma1::ptr() }
}

fn dma2() -> &'static DmaRegs {
    unsafe { &*pac::Dma2::ptr() }
}

fn dma_regs(global_ch: usize) -> &'static DmaRegs {
    if global_ch < 4 {
        dma1()
    } else {
        dma2()
    }
}

fn local_ch(global_ch: usize) -> usize {
    global_ch & 3
}

/// Enable DMA1 and DMA2 clocks and controllers, and wire up the transfer-
/// complete interrupts so `wait_for_completion` actually resumes.
pub(crate) fn init() {
    rcc::enable_peripheral(0, 1 << DMA1_FCG_BIT);
    rcc::enable_peripheral(0, 1 << DMA2_FCG_BIT);

    dma1().en().modify(|r, w| unsafe { w.bits(r.bits() | 1) });
    dma2().en().modify(|r, w| unsafe { w.bits(r.bits() | 1) });

    // Unmask the per-channel transfer-complete bits (`MSKTC`) in **INTMASK1**
    // for both controllers. Reset value masks everything; clearing bits[3:0]
    // lets each channel's CHCTL.IE actually propagate a TC event to the NVIC.
    //
    // Note: INTMASK0 is for *error* masks (MSKTRNERR at [3:0], MSKREQERR at
    // [19:16]), not transfer-complete. Using INTMASK0 here would silently
    // leave TC interrupts masked → `wait_for_completion` would spin in WFE
    // forever even though the DMA transfer itself finished correctly.
    dma1().intmask1().modify(|r, w| unsafe { w.bits(r.bits() & !0xF) });
    dma2().intmask1().modify(|r, w| unsafe { w.bits(r.bits() & !0xF) });

    // Clear any stale TC/BTC/TRNERR/REQERR flags that may have been left over
    // from before our reset (MCUBoot uses DMA for flash swap). HC32's INTC
    // uses **edge detection** on the TC signal, so if a TC latch was already
    // high when we unmask, the subsequent `0→1` transition of our own
    // transfer wouldn't be detected and `wait_for_completion` would hang
    // forever even though the DMA transfer itself finished correctly.
    dma1().intclr0().write(|w| unsafe { w.bits(0x000F_000F) });
    dma1().intclr1().write(|w| unsafe { w.bits(0x000F_000F) });
    dma2().intclr0().write(|w| unsafe { w.bits(0x000F_000F) });
    dma2().intclr1().write(|w| unsafe { w.bits(0x000F_000F) });

    // Route each DMA channel's TC event to its dedicated NVIC IRQ line.
    // The extern "C" handlers below dispatch those back into `on_interrupt`.
    for i in 0..8 {
        unsafe {
            crate::intc::irq_setup(DMA_TC_IRQS[i], DMA_TC_SOURCES[i], DMA_IRQ_PRIORITY);
        }
    }

    // Route the aggregate TRNERR / REQERR events for each controller so
    // bus / request-overflow errors don't silently deadlock the DMA
    // chain (see `DMA_ERR_IRQS` doc comment above).
    for i in 0..2 {
        unsafe {
            crate::intc::irq_setup(DMA_ERR_IRQS[i], DMA_ERR_SOURCES[i], DMA_IRQ_PRIORITY);
        }
    }

    // Unmask the per-channel error bits too: `INTMASK0` reset value has
    // REQERR[3:2] set (bit 18, 19). Clear bits 0..3 and 16..19 so every
    // channel's TRNERR / REQERR can propagate.
    dma1()
        .intmask0()
        .modify(|r, w| unsafe { w.bits(r.bits() & !0x000F_000F) });
    dma2()
        .intmask0()
        .modify(|r, w| unsafe { w.bits(r.bits() & !0x000F_000F) });
}

/// Set the AOS trigger source for a DMA channel.
///
/// The lower 9 bits (`TRGSEL[8:0]`) select the AOS event source from the
/// ~400-entry event catalogue; bits `[31:30]` are the COMTRG enables, which we
/// always leave cleared for regular single-source triggering.
pub unsafe fn set_trigger_source(global_ch: usize, source: u32) {
    let aos = unsafe { &*pac::Aos::ptr() };
    let local = (global_ch & 3) as u32;
    let bits = source & 0x1ff;
    if global_ch < 4 {
        match local {
            0 => {
                aos.dma1_trgsel0().write(|w| unsafe { w.bits(bits) });
            }
            1 => {
                aos.dma1_trgsel1().write(|w| unsafe { w.bits(bits) });
            }
            2 => {
                aos.dma1_trgsel2().write(|w| unsafe { w.bits(bits) });
            }
            3 => {
                aos.dma1_trgsel3().write(|w| unsafe { w.bits(bits) });
            }
            _ => unreachable!(),
        }
    } else {
        match local {
            0 => {
                aos.dma2_trgsel0().write(|w| unsafe { w.bits(bits) });
            }
            1 => {
                aos.dma2_trgsel1().write(|w| unsafe { w.bits(bits) });
            }
            2 => {
                aos.dma2_trgsel2().write(|w| unsafe { w.bits(bits) });
            }
            3 => {
                aos.dma2_trgsel3().write(|w| unsafe { w.bits(bits) });
            }
            _ => unreachable!(),
        }
    }
}

/// Configure a DMA channel for a transfer.
pub unsafe fn configure_channel(
    global_ch: usize,
    src: u32,
    dst: u32,
    block_size: u16,
    transfer_count: u16,
    chctl: u32,
) {
    let r = dma_regs(global_ch);
    let dtctl = ((transfer_count as u32) << 16) | (block_size as u32);

    match local_ch(global_ch) {
        0 => {
            r.sar0().write(|w| unsafe { w.bits(src) });
            r.dar0().write(|w| unsafe { w.bits(dst) });
            r.dtctl0().write(|w| unsafe { w.bits(dtctl) });
            r.chctl0().write(|w| unsafe { w.bits(chctl) });
        }
        1 => {
            r.sar1().write(|w| unsafe { w.bits(src) });
            r.dar1().write(|w| unsafe { w.bits(dst) });
            r.dtctl1().write(|w| unsafe { w.bits(dtctl) });
            r.chctl1().write(|w| unsafe { w.bits(chctl) });
        }
        2 => {
            r.sar2().write(|w| unsafe { w.bits(src) });
            r.dar2().write(|w| unsafe { w.bits(dst) });
            r.dtctl2().write(|w| unsafe { w.bits(dtctl) });
            r.chctl2().write(|w| unsafe { w.bits(chctl) });
        }
        3 => {
            r.sar3().write(|w| unsafe { w.bits(src) });
            r.dar3().write(|w| unsafe { w.bits(dst) });
            r.dtctl3().write(|w| unsafe { w.bits(dtctl) });
            r.chctl3().write(|w| unsafe { w.bits(chctl) });
        }
        _ => unreachable!(),
    }
}

/// Lightweight DMA reload: clear CHEN, update SAR / DAR / DTCTL, clear
/// any pending error/completion flags, then re-enable the channel.
///
/// Mirrors Zephyr's `dma_hc32_reload()` (`hdsc/drivers/dma/dma_hc32.c`):
/// the order **disable → reconfigure → re-enable** is mandatory even
/// when hardware has auto-cleared CHEN on TC. Otherwise any AOS pulse
/// arriving while we're mid-update could latch the old SAR/DAR and
/// fire a spurious transfer against a stale source address, causing a
/// bus TRNERR. Unlike [`configure_channel`] this does **not** touch
/// `CHCTL` (HSIZE, SINC/DINC, IE, repeat counts) or the AOS `TRGSEL`,
/// which stay valid across the chain.
pub unsafe fn reload_channel(global_ch: usize, src: u32, dst: u32, block_size: u16, transfer_count: u16) {
    let r = dma_regs(global_ch);
    let ch = local_ch(global_ch);
    let mask = 1u32 << ch;

    r.chen().modify(|rv, w| unsafe { w.bits(rv.bits() & !mask) });

    r.intclr0().write(|w| unsafe { w.bits(mask | (mask << 16)) });
    r.intclr1().write(|w| unsafe { w.bits(mask) });

    let dtctl = ((transfer_count as u32) << 16) | (block_size as u32);
    match ch {
        0 => {
            r.sar0().write(|w| unsafe { w.bits(src) });
            r.dar0().write(|w| unsafe { w.bits(dst) });
            r.dtctl0().write(|w| unsafe { w.bits(dtctl) });
        }
        1 => {
            r.sar1().write(|w| unsafe { w.bits(src) });
            r.dar1().write(|w| unsafe { w.bits(dst) });
            r.dtctl1().write(|w| unsafe { w.bits(dtctl) });
        }
        2 => {
            r.sar2().write(|w| unsafe { w.bits(src) });
            r.dar2().write(|w| unsafe { w.bits(dst) });
            r.dtctl2().write(|w| unsafe { w.bits(dtctl) });
        }
        3 => {
            r.sar3().write(|w| unsafe { w.bits(src) });
            r.dar3().write(|w| unsafe { w.bits(dst) });
            r.dtctl3().write(|w| unsafe { w.bits(dtctl) });
        }
        _ => unreachable!(),
    }

    r.chen().modify(|rv, w| unsafe { w.bits(rv.bits() | mask) });
}

/// Clear the transfer-complete latch for a single channel.
///
/// Writes the bit into INTCLR1[TC_n]. Use before arming a transfer so the
/// edge-detector on the INTC side gets a clean 0→1 transition when the
/// transfer actually completes.
pub unsafe fn clear_tc_flag(global_ch: usize) {
    let r = dma_regs(global_ch);
    let ch = local_ch(global_ch);
    r.intclr1().write(|w| unsafe { w.bits(1 << ch) });
}

/// Enable a DMA channel.
pub unsafe fn channel_enable(global_ch: usize) {
    let r = dma_regs(global_ch);
    let ch = local_ch(global_ch);
    r.chen().modify(|rv, w| unsafe { w.bits(rv.bits() | (1 << ch)) });
}

/// Disable a DMA channel immediately. Aborts any in-flight transfer — the
/// downstream peripheral (e.g. I2S FIFO) may be left half-drained, so the
/// caller is responsible for resetting the peripheral side as well.
pub unsafe fn channel_disable(global_ch: usize) {
    let r = dma_regs(global_ch);
    let ch = local_ch(global_ch);
    r.chen().modify(|rv, w| unsafe { w.bits(rv.bits() & !(1u32 << ch)) });
    // Clear any residual TC latch and software completion flag so the next
    // transfer begins with a clean slate.
    r.intclr1().write(|w| unsafe { w.bits(1 << ch) });
    CHANNEL_COMPLETE[global_ch].store(false, Ordering::Release);
}

/// Handle DMA transfer-complete interrupt.
pub(crate) fn on_interrupt(global_ch: usize) {
    let r = dma_regs(global_ch);
    let ch = local_ch(global_ch);

    // Transfer-complete status/clear live in INTSTAT1/INTCLR1 (bits[3:0] = TC).
    // INTSTAT0/INTCLR0 are for error flags (TRNERR/REQERR) and must not be
    // used here.
    let stat = r.intstat1().read().bits();
    if stat & (1 << ch) != 0 {
        r.intclr1().write(|w| unsafe { w.bits(1 << ch) });
    }

    // Run the optional channel-specific callback first — this lets I2S (or
    // any ring-buffered peripheral driver) re-arm the next buffer with the
    // lowest possible latency so the downstream FIFO never underruns.
    let cb_ptr = CHANNEL_CALLBACKS[global_ch].load(Ordering::Acquire);
    if !cb_ptr.is_null() {
        let cb: ChannelCallback = unsafe { core::mem::transmute(cb_ptr) };
        cb(global_ch);
    }

    CHANNEL_COMPLETE[global_ch].store(true, Ordering::Release);
    CHANNEL_WAKERS[global_ch].wake();
}

/// Return `true` if the channel's TC flag is currently set in INTSTAT1
/// regardless of whether the ISR has run.
fn channel_tc_set(global_ch: usize) -> bool {
    let r = dma_regs(global_ch);
    let ch = local_ch(global_ch);
    (r.intstat1().read().bits() & (1 << ch)) != 0
}

/// Clear both the hardware TC flag and our software completion latch, so
/// the next transfer starts with a clean slate.
fn clear_completion(global_ch: usize) {
    let r = dma_regs(global_ch);
    let ch = local_ch(global_ch);
    r.intclr1().write(|w| unsafe { w.bits(1 << ch) });
    CHANNEL_COMPLETE[global_ch].store(false, Ordering::Relaxed);
}

/// Async wait for a DMA channel transfer to complete.
///
/// The primary signal is `CHANNEL_COMPLETE[global_ch]`, set by `on_interrupt`
/// when the per-channel TC IRQ fires. As a robustness fallback we also poll
/// the hardware TC latch in `INTSTAT1` directly, so the future still
/// resolves if the INTC happens not to route the TC event to the NVIC (we've
/// observed this edge case with the current INTC configuration on
/// HC32F460).
///
/// Between polls we use a short `Timer::after` delay so that the time driver
/// and other tasks (notably the watchdog feeder) still make progress — a
/// tight `wake_by_ref()` self-nudge loop would monopolise the executor and
/// eventually trip the WDT during long flash operations.
pub async fn wait_for_completion(global_ch: usize) {
    // Fast path: if TC already set or ISR already woke us, return immediately.
    if CHANNEL_COMPLETE[global_ch].load(Ordering::Acquire) || channel_tc_set(global_ch) {
        clear_completion(global_ch);
        return;
    }

    // Slow path: poll + short yield. DMA transfers used by SPI are small
    // (up to 64 KiB @ µs-per-byte), and the outer peripheral (SPI) adds
    // its own wire latency, so a 50 µs poll cadence is plenty.
    loop {
        let done = poll_fn(|cx| {
            if CHANNEL_COMPLETE[global_ch].load(Ordering::Acquire) || channel_tc_set(global_ch) {
                clear_completion(global_ch);
                return Poll::Ready(true);
            }
            CHANNEL_WAKERS[global_ch].register(cx.waker());
            if CHANNEL_COMPLETE[global_ch].load(Ordering::Acquire) || channel_tc_set(global_ch) {
                clear_completion(global_ch);
                return Poll::Ready(true);
            }
            Poll::Ready(false)
        })
        .await;
        if done {
            return;
        }
        embassy_time::Timer::after(embassy_time::Duration::from_micros(50)).await;
    }
}

pub(crate) trait SealedChannel {
    fn global_index(&self) -> usize;
}

#[allow(private_bounds)]
pub trait Channel: SealedChannel + embassy_hal_internal::PeripheralType + 'static {}

macro_rules! impl_dma_channel {
    ($name:ident, $idx:expr) => {
        impl SealedChannel for crate::chips::hc32f460::peripherals::$name {
            fn global_index(&self) -> usize {
                $idx
            }
        }
        impl Channel for crate::chips::hc32f460::peripherals::$name {}
    };
}

impl_dma_channel!(DMA1_CH0, 0);
impl_dma_channel!(DMA1_CH1, 1);
impl_dma_channel!(DMA1_CH2, 2);
impl_dma_channel!(DMA1_CH3, 3);
impl_dma_channel!(DMA2_CH0, 4);
impl_dma_channel!(DMA2_CH1, 5);
impl_dma_channel!(DMA2_CH2, 6);
impl_dma_channel!(DMA2_CH3, 7);

// Transfer-complete ISRs. One per global channel index; pinned to the IRQ
// lines listed in `DMA_TC_IRQS` via `irq_setup()` in `init()`. Keep these as
// plain `#[no_mangle]` externs so they live even without `bind_interrupts!`.
#[no_mangle]
unsafe extern "C" fn INT040() {
    on_interrupt(0);
}
#[no_mangle]
unsafe extern "C" fn INT041() {
    on_interrupt(1);
}
#[no_mangle]
unsafe extern "C" fn INT042() {
    on_interrupt(2);
}
#[no_mangle]
unsafe extern "C" fn INT043() {
    on_interrupt(3);
}
#[no_mangle]
unsafe extern "C" fn INT044() {
    on_interrupt(4);
}
#[no_mangle]
unsafe extern "C" fn INT045() {
    on_interrupt(5);
}
#[no_mangle]
unsafe extern "C" fn INT046() {
    on_interrupt(6);
}
#[no_mangle]
unsafe extern "C" fn INT047() {
    on_interrupt(7);
}

/// Aggregate error ISR (called once per DMA controller). Scans all four
/// channels for pending TRNERR / REQERR flags, clears them, updates the
/// per-channel `ERR_COUNT` counter, and wakes any task waiting on the
/// channel so it can observe the failure rather than hang forever.
pub(crate) fn on_error_interrupt(controller: usize) {
    let base_global = if controller == 0 { 0 } else { 4 };
    let r = if controller == 0 { dma1() } else { dma2() };
    let stat = r.intstat0().read().bits();
    let trnerr = stat & 0x0000_000F;
    let reqerr = (stat >> 16) & 0x0000_000F;
    let pending = trnerr | reqerr;
    if pending == 0 {
        return;
    }
    r.intclr0().write(|w| unsafe { w.bits((trnerr) | (reqerr << 16)) });
    for ch in 0..4 {
        if pending & (1 << ch) == 0 {
            continue;
        }
        let global_ch = base_global + ch;
        ERR_COUNT[global_ch].fetch_add(1, Ordering::Relaxed);
        // Make sure the channel is fully stopped — on TRNERR the
        // hardware already cleared CHEN, but on REQERR (pure request
        // overflow) it didn't. Either way forcing CHEN=0 here prevents
        // further triggers from hitting a half-configured channel.
        r.chen().modify(|rv, w| unsafe { w.bits(rv.bits() & !(1u32 << ch)) });
        CHANNEL_COMPLETE[global_ch].store(true, Ordering::Release);
        CHANNEL_WAKERS[global_ch].wake();
    }
}

#[no_mangle]
unsafe extern "C" fn INT048() {
    on_error_interrupt(0);
}
#[no_mangle]
unsafe extern "C" fn INT049() {
    on_error_interrupt(1);
}
