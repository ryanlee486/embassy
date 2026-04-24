use core::ptr;

const INTC_BASE: usize = 0x4005_1000;
const SEL_OFFSET: usize = 0x005C;
const SEL_STRIDE: usize = 4;
const NUM_SEL_IRQS: u16 = 128;
const TOTAL_IRQS: u16 = 143;

// VSSEL registers for shared interrupts (IRQ 128-142)
// Offset = SEL_OFFSET + 128*4 = 0x005C + 0x200 = 0x025C
const VSSEL_OFFSET: usize = 0x025C;
const VSSEL_STRIDE: usize = 4;

fn sel_addr(irq: u16) -> *mut u32 {
    (INTC_BASE + SEL_OFFSET + (irq as usize) * SEL_STRIDE) as *mut u32
}

fn vssel_addr(irq: u16) -> *mut u32 {
    debug_assert!(irq >= NUM_SEL_IRQS && irq < TOTAL_IRQS);
    let idx = (irq - NUM_SEL_IRQS) as usize;
    (INTC_BASE + VSSEL_OFFSET + idx * VSSEL_STRIDE) as *mut u32
}

/// Route a peripheral event source to a dedicated NVIC IRQ line (0..127).
///
/// # Safety
/// Must not be called concurrently for the same IRQ.
pub unsafe fn irq_register(irq: u16, source: u32) {
    debug_assert!(irq < NUM_SEL_IRQS);
    ptr::write_volatile(sel_addr(irq), source);
}

/// Read the current source selection for an IRQ line (0..127).
pub unsafe fn irq_read_sel(irq: u16) -> u32 {
    debug_assert!(irq < NUM_SEL_IRQS);
    ptr::read_volatile(sel_addr(irq))
}

/// Enable one or more event sources on a shared IRQ line (128..142).
///
/// # Safety
/// Must not be called concurrently for the same IRQ.
pub unsafe fn irq_register_shared(irq: u16, sources: &[u32]) {
    debug_assert!(irq >= NUM_SEL_IRQS && irq < TOTAL_IRQS);
    let addr = vssel_addr(irq);
    let mut val = ptr::read_volatile(addr);
    for &src in sources {
        val |= 1u32 << src;
    }
    ptr::write_volatile(addr, val);
}

/// Zero all 128 SEL registers, clearing all interrupt source mappings.
pub fn clear_all() {
    for irq in 0..NUM_SEL_IRQS {
        unsafe {
            ptr::write_volatile(sel_addr(irq), 0);
        }
    }
}

/// Enable an EXTI line via the shared VSSEL mechanism on IRQ 128.
pub fn exti_enable(line: u8) {
    debug_assert!(line < 16);
    let addr = vssel_addr(128);
    unsafe {
        let val = ptr::read_volatile(addr);
        ptr::write_volatile(addr, val | (1u32 << line));
    }
}

/// Disable an EXTI line on IRQ 128.
pub fn exti_disable(line: u8) {
    debug_assert!(line < 16);
    let addr = vssel_addr(128);
    unsafe {
        let val = ptr::read_volatile(addr);
        ptr::write_volatile(addr, val & !(1u32 << line));
    }
}

/// Route a peripheral event source to an NVIC IRQ line, set its priority,
/// and enable (unmask) the line in the NVIC.
///
/// `irq` is the NVIC line number (0..127).
/// `source` is the INTC event source ID.
/// `priority` is the NVIC priority (4-bit on HC32F460, shifted into upper nibble).
///
/// # Safety
/// Must not be called concurrently for the same IRQ.
pub unsafe fn irq_setup(irq: u16, source: u32, priority: u8) {
    use cortex_m::peripheral::NVIC;
    debug_assert!(irq < NUM_SEL_IRQS);

    let irq_nr: crate::pac::Interrupt = core::mem::transmute(irq);

    ptr::write_volatile(sel_addr(irq), source);

    let mut nvic: NVIC = core::mem::transmute(());
    nvic.set_priority(irq_nr, priority);
    NVIC::unmask(irq_nr);
}
