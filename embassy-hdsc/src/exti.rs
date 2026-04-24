use core::future::poll_fn;
use core::task::Poll;

use embassy_sync::waitqueue::AtomicWaker;

use crate::intc;

// INTC base: 0x4005_1000
const INTC_BASE: usize = 0x4005_1000;
const EIRQCR_BASE: usize = INTC_BASE + 0x10; // EIRQCR0 at offset 0x10, stride 4
const EIFR: usize = INTC_BASE + 0x54;
const EICFR: usize = INTC_BASE + 0x58;

// EIRQCR bit layout:
//   [1:0] EIRQTRG — trigger type: 0=low-level, 1=rising, 2=falling, 3=both edges
//   [5:4] EISMPCLK — filter sample clock
//   [7]   EFEN — filter enable

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum ExtiTrigger {
    LowLevel = 0,
    RisingEdge = 1,
    FallingEdge = 2,
    BothEdges = 3,
}

static EXTI_WAKERS: [AtomicWaker; 16] = [const { AtomicWaker::new() }; 16];

/// Configure an external interrupt line's trigger mode.
///
/// `line`: 0..15
pub fn configure(line: u8, trigger: ExtiTrigger) {
    debug_assert!(line < 16);
    let addr = (EIRQCR_BASE + (line as usize) * 4) as *mut u32;
    unsafe {
        let mut val = core::ptr::read_volatile(addr);
        // Clear EIRQTRG[1:0] and EFEN
        val &= !0b1000_0011;
        // Set trigger
        val |= trigger as u32;
        // Enable filter (EFEN=1) with default EISMPCLK
        val |= 1 << 7;
        core::ptr::write_volatile(addr, val);
    }

    // Enable this line on shared IRQ 128 via VSSEL
    intc::exti_enable(line);
}

/// Clear the pending flag for a line.
fn clear_pending(line: u8) {
    unsafe {
        core::ptr::write_volatile(EICFR as *mut u32, 1 << line);
    }
}

/// Read the pending flag register.
fn read_pending() -> u32 {
    unsafe { core::ptr::read_volatile(EIFR as *const u32) }
}

/// Async wait for an external interrupt event on the given line.
///
/// The line must be configured with [`configure`] before calling this.
pub async fn wait_for_event(line: u8) {
    debug_assert!(line < 16);

    clear_pending(line);

    poll_fn(|cx| {
        let pending = read_pending();
        if pending & (1 << line) != 0 {
            clear_pending(line);
            Poll::Ready(())
        } else {
            EXTI_WAKERS[line as usize].register(cx.waker());
            let pending = read_pending();
            if pending & (1 << line) != 0 {
                clear_pending(line);
                Poll::Ready(())
            } else {
                Poll::Pending
            }
        }
    })
    .await
}

/// EXTI shared interrupt handler. Called from IRQ 128 handler (Int128_Handler).
#[allow(unused)]
pub(crate) fn on_interrupt() {
    let pending = read_pending();

    for line in 0..16u8 {
        if pending & (1 << line) != 0 {
            clear_pending(line);
            EXTI_WAKERS[line as usize].wake();
        }
    }
}
