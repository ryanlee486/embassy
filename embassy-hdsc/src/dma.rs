use core::future::poll_fn;
use core::sync::atomic::{AtomicBool, Ordering};
use core::task::Poll;

use embassy_sync::waitqueue::AtomicWaker;

use crate::rcc;

// DMA1 base: 0x4005_3000, DMA2 base: 0x4005_3400
const DMA1_BASE: usize = 0x4005_3000;
const DMA2_BASE: usize = 0x4005_3400;

// Register offsets within a DMA controller
const DMA_EN: usize = 0x00;
const DMA_INTSTAT0: usize = 0x04;
const DMA_INTCLR0: usize = 0x14;
const DMA_CHEN: usize = 0x1C;

// Per-channel offsets (stride = 0x40 between channels)
const CH_SAR: usize = 0x40;
const CH_DAR: usize = 0x44;
const CH_DTCTL: usize = 0x48;
const CH_CHCTL: usize = 0x5C;
const CH_STRIDE: usize = 0x40;

// AOS trigger source registers for DMA channels
// DMA1 ch0-ch3: 0x4001_0814 + 4*ch
// DMA2 ch0-ch3: 0x4001_0824 + 4*ch
const AOS_DMA1_TRIG_BASE: usize = 0x4001_0814;
const AOS_DMA2_TRIG_BASE: usize = 0x4001_0824;

// FCG0 bits: DMA1=bit14, DMA2=bit15
const DMA1_FCG_BIT: u32 = 14;
const DMA2_FCG_BIT: u32 = 15;

// 8 channels total: DMA1_CH0..3 (0..3), DMA2_CH0..3 (4..7)
pub(crate) static CHANNEL_WAKERS: [AtomicWaker; 8] = [const { AtomicWaker::new() }; 8];
pub(crate) static CHANNEL_COMPLETE: [AtomicBool; 8] = [const { AtomicBool::new(false) }; 8];

fn dma_base(global_ch: usize) -> usize {
    if global_ch < 4 {
        DMA1_BASE
    } else {
        DMA2_BASE
    }
}

fn local_ch(global_ch: usize) -> usize {
    global_ch & 3
}

/// Enable DMA1 and DMA2 clocks and controllers.
pub(crate) fn init() {
    rcc::enable_peripheral(0, 1 << DMA1_FCG_BIT);
    rcc::enable_peripheral(0, 1 << DMA2_FCG_BIT);

    // Enable both DMA controllers
    unsafe {
        let dma1_en = (DMA1_BASE + DMA_EN) as *mut u32;
        core::ptr::write_volatile(dma1_en, core::ptr::read_volatile(dma1_en) | 1);

        let dma2_en = (DMA2_BASE + DMA_EN) as *mut u32;
        core::ptr::write_volatile(dma2_en, core::ptr::read_volatile(dma2_en) | 1);
    }
}

/// Set the AOS trigger source for a DMA channel.
///
/// `global_ch`: 0..3 = DMA1_CH0..CH3, 4..7 = DMA2_CH0..CH3
pub unsafe fn set_trigger_source(global_ch: usize, source: u32) {
    let (base, ch) = if global_ch < 4 {
        (AOS_DMA1_TRIG_BASE, global_ch)
    } else {
        (AOS_DMA2_TRIG_BASE, global_ch - 4)
    };
    core::ptr::write_volatile((base + ch * 4) as *mut u32, source);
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
    let base = dma_base(global_ch);
    let ch = local_ch(global_ch);
    let ch_base = base + CH_SAR + ch * CH_STRIDE;

    core::ptr::write_volatile((ch_base + (CH_SAR - CH_SAR)) as *mut u32, src);
    core::ptr::write_volatile((ch_base + (CH_DAR - CH_SAR)) as *mut u32, dst);
    let dtctl = ((transfer_count as u32) << 16) | (block_size as u32);
    core::ptr::write_volatile((ch_base + (CH_DTCTL - CH_SAR)) as *mut u32, dtctl);
    core::ptr::write_volatile((ch_base + (CH_CHCTL - CH_SAR)) as *mut u32, chctl);
}

/// Enable a DMA channel.
pub unsafe fn channel_enable(global_ch: usize) {
    let base = dma_base(global_ch);
    let ch = local_ch(global_ch);
    let chen = (base + DMA_CHEN) as *mut u32;
    let val = core::ptr::read_volatile(chen);
    core::ptr::write_volatile(chen, val | (1 << ch));
}

/// Handle DMA transfer-complete interrupt.
/// `global_ch`: 0..7 identifying which channel completed.
pub(crate) fn on_interrupt(global_ch: usize) {
    let base = dma_base(global_ch);
    let ch = local_ch(global_ch);

    unsafe {
        // Check TC flag in INTSTAT0
        let stat = core::ptr::read_volatile((base + DMA_INTSTAT0) as *const u32);
        if stat & (1 << ch) != 0 {
            // Clear TC flag
            core::ptr::write_volatile((base + DMA_INTCLR0) as *mut u32, 1 << ch);
        }
    }

    CHANNEL_COMPLETE[global_ch].store(true, Ordering::Release);
    CHANNEL_WAKERS[global_ch].wake();
}

/// Async wait for a DMA channel transfer to complete.
pub async fn wait_for_completion(global_ch: usize) {
    poll_fn(|cx| {
        if CHANNEL_COMPLETE[global_ch].load(Ordering::Acquire) {
            CHANNEL_COMPLETE[global_ch].store(false, Ordering::Relaxed);
            Poll::Ready(())
        } else {
            CHANNEL_WAKERS[global_ch].register(cx.waker());
            if CHANNEL_COMPLETE[global_ch].load(Ordering::Acquire) {
                CHANNEL_COMPLETE[global_ch].store(false, Ordering::Relaxed);
                Poll::Ready(())
            } else {
                Poll::Pending
            }
        }
    })
    .await
}

pub(crate) trait SealedChannel {
    fn global_index(&self) -> usize;
}

#[allow(private_bounds)]
pub trait Channel: SealedChannel + 'static {}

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
