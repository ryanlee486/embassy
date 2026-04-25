#![no_std]
#![allow(async_fn_in_trait)]

#[cfg(not(hc32f460))]
compile_error!("No chip feature selected. Enable exactly one of: hc32f460");

#[cfg(not(any(feature = "static-config", feature = "runtime-config")))]
compile_error!("Enable at least one peripheral configuration mode: static-config or runtime-config");

// Cortex-M pre_init hook: runs BEFORE .bss/.data init (before any Rust code).
//
// When chain-loading from MCUBoot, the bootloader leaves MPU regions active
// (Region 2 protects 0x1FFF_8000..0x1FFF_80FF as read-only) and BASEPRI may
// be non-zero. The cortex-m-rt startup code zeroes .bss in RAM, which faults
// on the MPU-protected region. This must be cleaned up in pure assembly before
// any memory initialization occurs.
//
// This cannot live in embassy_hdsc::init() because init() runs inside main(),
// which is AFTER .bss zeroing. The boot sequence is:
//   reset → __pre_init → zero .bss → copy .data → main → embassy_hdsc::init()
// Stack configuration note (why we re-init MSP + force MSP thread mode):
//
// MCUBoot hands off to the app with the CPU in an inconsistent SP state on
// this platform — `CONTROL[SPSEL] = 1` (thread-mode uses PSP) and PSP set to
// some address inside MCUBoot's own RAM working area. On the C1 board that
// lands right inside our 18 KiB `AUDIO_BUFS` bss (~0x1fffcbe8). Embassy's
// executor then runs on that stale PSP and every `critical_section::with` or
// waker registration eventually scribbles 16-bit audio samples over live
// task / waker state, which manifests as an `INVSTATE` HardFault with a
// stacked PC like `0x0a9e0a9e` (the same 16-bit sample repeated — a smoking
// gun for "the stack is inside the stereo audio buffer").
//
// Cortex-M-rt's default reset handler only touches MSP when the `set-sp`
// feature is enabled (and never CONTROL), so we do it ourselves here. Must
// run before `.bss` zero-init, hence inside `__pre_init` and in pure asm
// (Rust code would already be using the bad SP).
core::arch::global_asm!(
    ".section .text.__pre_init",
    ".global __pre_init",
    ".thumb_func",
    "__pre_init:",
    // NOTE: MSP is loaded from `_stack_start` by cortex-m-rt's Reset
    // handler itself (enabled via the `set-sp` cargo feature in the
    // application crate). Doing it here instead is tempting but dicey:
    // __pre_init is called via `bl` from Reset, which pushes LR to the
    // current SP *before* we run — so if CONTROL[SPSEL]=1 (MCUBoot
    // hands us off on PSP) the LR save already corrupted whatever PSP
    // points at, and fixing MSP later cannot undo that.
    //
    // Force thread-mode stack select to MSP (CONTROL[SPSEL]=0) and
    //    drop any stale privilege bit the bootloader may have left on.
    //    PSP stays wherever MCUBoot left it — we just stop using it.
    "mov  r0, #0",
    "msr  CONTROL, r0",
    "isb",
    // 3. Clear BASEPRI — MCUBoot can leave it non-zero, which would
    //    silently mask every interrupt priority below that threshold
    //    and cause mysterious "my IRQ never fires" bugs at runtime.
    "msr  BASEPRI, r0",
    // 4. Disable all 8 MPU regions — MCUBoot region 2 otherwise marks
    //    0x1FFF_8000..0x1FFF_80FF as read-only, which traps the
    //    cortex-m-rt `.bss` zero loop in a bus fault.
    "ldr  r3, =0xE000ED94", // MPU_CTRL address
    "mov  r1, #0",
    "mov  r2, #0",
    "1:",
    "str  r2, [r3, #4]",  // MPU_RNR = region number
    "str  r1, [r3, #12]", // MPU_RASR = 0 (disable region)
    "adds r2, r2, #1",
    "cmp  r2, #8",
    "bne  1b",
    "str  r1, [r3]", // MPU_CTRL = 0
    "dsb  sy",
    "isb  sy",
    "bx   lr",
);

#[macro_use]
mod fmt;

#[cfg(feature = "unstable-pac")]
pub use hc32f460_pac as pac;
#[cfg(not(feature = "unstable-pac"))]
pub(crate) use hc32f460_pac as pac;

pub mod chips;

#[cfg(hc32f460)]
pub use chips::hc32f460::{init, interrupt, Peripherals};

pub mod gpio;
pub mod intc;
pub mod rcc;

#[cfg(usart)]
pub mod usart;

#[cfg(dma)]
pub mod dma;

#[cfg(exti)]
pub mod exti;

#[cfg(i2s)]
pub mod i2s;

#[cfg(wdt)]
pub mod wdg;

#[cfg(trng)]
pub mod rng;

#[cfg(spi)]
pub mod spi;

#[cfg(i2c)]
pub mod i2c;

#[cfg(flash_peripheral)]
pub mod flash;

pub mod crc;

#[cfg(feature = "static-config")]
pub mod board_config {
    include!(concat!(env!("OUT_DIR"), "/hdsc_board_config.rs"));
}

#[cfg(feature = "_time-driver")]
mod time_driver;

pub struct Config {
    pub rcc: rcc::Config,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            rcc: rcc::Config::default(),
        }
    }
}

#[macro_export]
macro_rules! bind_interrupts {
    ($(#[$attr:meta])* $vis:vis struct $name:ident {
        $(
            $(#[cfg($cond_irq:meta)])?
            $irq:ident => $(
                $(#[cfg($cond_handler:meta)])?
                $handler:ty
            ),*;
        )*
    }) => {
        $(#[$attr])*
        $vis struct $name;

        $(
            $(#[cfg($cond_irq)])?
            #[allow(non_snake_case)]
            #[no_mangle]
            unsafe extern "C" fn $irq() {
                $(
                    $(#[cfg($cond_handler)])?
                    <$handler as $crate::interrupt::typelevel::Handler<$crate::interrupt::typelevel::$irq>>::on_interrupt();
                )*
            }
        )*
    };
}
