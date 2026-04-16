# Embassy HDSC HC32F460 Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Create `embassy-hdsc`, a minimal embassy HAL for the HC32F460 Cortex-M4F, with svd2rust PAC, async drivers, and MCUBoot support.

**Architecture:** Two crates — `hc32f460-pac` (svd2rust-generated register access) and `embassy-hdsc` (HAL mirroring embassy-mcxa patterns). Feature-per-family chip selection (`hc32f460`). Interrupt routing via INTC SEL/VSSEL registers. TimerA-based time driver at 1 MHz.

**Tech Stack:** Rust (no_std, `thumbv7em-none-eabi`), `svd2rust`, `embassy-hal-internal`, `embedded-hal` 1.0, `embedded-hal-async`, `defmt`

---

## Implementation Status

| Phase | Status | Commit | Notes |
|-------|--------|--------|-------|
| **Phase 1 — PAC & Minimal Boot** (Tasks 1-8) | **COMPLETE** | `6e9be85`..`ab6bd03` | PAC (143 IRQ vectors), HAL scaffold, INTC, RCC, GPIO, blocking USART, examples |
| **Phase 2 — Async Core** (Tasks 9-13) | **COMPLETE** | `53b3372` | Time driver (TimerA1), DMA (8 ch), async USART, EXTI, expanded init |
| **Phase 3 — App Peripherals** (Tasks 14-17) | **COMPLETE** | `089ced0` | I2S, WDT/SWDT, TRNG, CRC |
| **Phase 4 — Bus & Storage** (Tasks 18-20) | **COMPLETE** | `86130d4` | SPI, I2C, Flash (NorFlash trait) |
| **Validation** (Tasks 21-22) | **COMPLETE** | `3dcf12e` | All builds pass, 6 examples |

**Crate stats:** `embassy-hdsc` = 3,708 lines across 19 source files. `hc32f460-pac` = svd2rust-generated from official SVD.

**Known issues for hardware validation:**
1. Timer tick accuracy: PCLK1/128 = ~781 kHz, not exactly 1 MHz. Needs prescaler tuning or PCLK adjustment.
2. USART baud rate fractional divider uses simplified max value (0x7F). Needs proper calculation for non-standard rates.
3. I2S DMA trigger sources incomplete — only I2S3 TX source defined, others need datasheet verification.
4. All register offsets derived from SVD/PAC — need on-hardware verification.
5. AF pin numbers in examples are placeholders — need datasheet confirmation.

---

## Phase 1 — PAC Generation & Minimal Boot

### Task 1: Generate `hc32f460-pac` from SVD

**Files:**
- Create: `embassy/hc32f460-pac/Cargo.toml`
- Create: `embassy/hc32f460-pac/src/lib.rs` (generated)
- Create: `embassy/hc32f460-pac/device.x` (hand-written interrupt vectors)
- Copy: `platform-hc32f46x/misc/svd/HDSC_HC32F460.svd` → `embassy/hc32f460-pac/svd/HDSC_HC32F460.svd`

- [x] **Step 1: Create PAC crate scaffold and copy SVD**

```bash
mkdir -p embassy/hc32f460-pac/svd
cp platform-hc32f46x/misc/svd/HDSC_HC32F460.svd embassy/hc32f460-pac/svd/
```

Create `embassy/hc32f460-pac/Cargo.toml`:

```toml
[package]
name = "hc32f460-pac"
version = "0.1.0"
edition = "2021"

[dependencies]
cortex-m = "0.7"
cortex-m-rt = { version = "0.7", optional = true }
vcell = "0.1"

[features]
default = ["rt"]
rt = ["cortex-m-rt/device"]
```

- [x] **Step 2: Install svd2rust and form**

```bash
cargo install svd2rust --version 0.35.0
cargo install form --version 0.12.1
```

Expected: both install successfully. Confirm with `svd2rust --version` printing `0.35.0`.

- [x] **Step 3: Generate PAC source from SVD**

```bash
cd embassy/hc32f460-pac
svd2rust -i svd/HDSC_HC32F460.svd --target cortex-m -o src/
```

If `svd2rust` produces a single `lib.rs`, split it:

```bash
cd src
form -i lib.rs -o .
rm lib.rs.bak 2>/dev/null || true
cd ..
cargo fmt
```

Expected: `src/lib.rs` exists with `#![no_std]`, `pub mod` blocks for peripherals. If `svd2rust` errors on the SVD (e.g. missing fields), note the error and proceed to Step 4 for patching.

- [x] **Step 4: Write `device.x` interrupt vector table**

The SVD has no `<interrupt>` definitions. Create `embassy/hc32f460-pac/device.x` with 143 NVIC vectors (Int000–Int142). The HC32F460 INTC maps any peripheral source to any of these 143 lines via SEL registers, so the vector names are generic:

```
/* device.x — HC32F460 interrupt vectors (143 configurable lines) */
PROVIDE(Int000_Handler = DefaultHandler);
PROVIDE(Int001_Handler = DefaultHandler);
PROVIDE(Int002_Handler = DefaultHandler);
PROVIDE(Int003_Handler = DefaultHandler);
PROVIDE(Int004_Handler = DefaultHandler);
PROVIDE(Int005_Handler = DefaultHandler);
PROVIDE(Int006_Handler = DefaultHandler);
PROVIDE(Int007_Handler = DefaultHandler);
PROVIDE(Int008_Handler = DefaultHandler);
PROVIDE(Int009_Handler = DefaultHandler);
PROVIDE(Int010_Handler = DefaultHandler);
PROVIDE(Int011_Handler = DefaultHandler);
PROVIDE(Int012_Handler = DefaultHandler);
PROVIDE(Int013_Handler = DefaultHandler);
PROVIDE(Int014_Handler = DefaultHandler);
PROVIDE(Int015_Handler = DefaultHandler);
PROVIDE(Int016_Handler = DefaultHandler);
PROVIDE(Int017_Handler = DefaultHandler);
PROVIDE(Int018_Handler = DefaultHandler);
PROVIDE(Int019_Handler = DefaultHandler);
PROVIDE(Int020_Handler = DefaultHandler);
PROVIDE(Int021_Handler = DefaultHandler);
PROVIDE(Int022_Handler = DefaultHandler);
PROVIDE(Int023_Handler = DefaultHandler);
PROVIDE(Int024_Handler = DefaultHandler);
PROVIDE(Int025_Handler = DefaultHandler);
PROVIDE(Int026_Handler = DefaultHandler);
PROVIDE(Int027_Handler = DefaultHandler);
PROVIDE(Int028_Handler = DefaultHandler);
PROVIDE(Int029_Handler = DefaultHandler);
PROVIDE(Int030_Handler = DefaultHandler);
PROVIDE(Int031_Handler = DefaultHandler);
PROVIDE(Int032_Handler = DefaultHandler);
PROVIDE(Int033_Handler = DefaultHandler);
PROVIDE(Int034_Handler = DefaultHandler);
PROVIDE(Int035_Handler = DefaultHandler);
PROVIDE(Int036_Handler = DefaultHandler);
PROVIDE(Int037_Handler = DefaultHandler);
PROVIDE(Int038_Handler = DefaultHandler);
PROVIDE(Int039_Handler = DefaultHandler);
PROVIDE(Int040_Handler = DefaultHandler);
PROVIDE(Int041_Handler = DefaultHandler);
PROVIDE(Int042_Handler = DefaultHandler);
PROVIDE(Int043_Handler = DefaultHandler);
PROVIDE(Int044_Handler = DefaultHandler);
PROVIDE(Int045_Handler = DefaultHandler);
PROVIDE(Int046_Handler = DefaultHandler);
PROVIDE(Int047_Handler = DefaultHandler);
PROVIDE(Int048_Handler = DefaultHandler);
PROVIDE(Int049_Handler = DefaultHandler);
PROVIDE(Int050_Handler = DefaultHandler);
PROVIDE(Int051_Handler = DefaultHandler);
PROVIDE(Int052_Handler = DefaultHandler);
PROVIDE(Int053_Handler = DefaultHandler);
PROVIDE(Int054_Handler = DefaultHandler);
PROVIDE(Int055_Handler = DefaultHandler);
PROVIDE(Int056_Handler = DefaultHandler);
PROVIDE(Int057_Handler = DefaultHandler);
PROVIDE(Int058_Handler = DefaultHandler);
PROVIDE(Int059_Handler = DefaultHandler);
PROVIDE(Int060_Handler = DefaultHandler);
PROVIDE(Int061_Handler = DefaultHandler);
PROVIDE(Int062_Handler = DefaultHandler);
PROVIDE(Int063_Handler = DefaultHandler);
PROVIDE(Int064_Handler = DefaultHandler);
PROVIDE(Int065_Handler = DefaultHandler);
PROVIDE(Int066_Handler = DefaultHandler);
PROVIDE(Int067_Handler = DefaultHandler);
PROVIDE(Int068_Handler = DefaultHandler);
PROVIDE(Int069_Handler = DefaultHandler);
PROVIDE(Int070_Handler = DefaultHandler);
PROVIDE(Int071_Handler = DefaultHandler);
PROVIDE(Int072_Handler = DefaultHandler);
PROVIDE(Int073_Handler = DefaultHandler);
PROVIDE(Int074_Handler = DefaultHandler);
PROVIDE(Int075_Handler = DefaultHandler);
PROVIDE(Int076_Handler = DefaultHandler);
PROVIDE(Int077_Handler = DefaultHandler);
PROVIDE(Int078_Handler = DefaultHandler);
PROVIDE(Int079_Handler = DefaultHandler);
PROVIDE(Int080_Handler = DefaultHandler);
PROVIDE(Int081_Handler = DefaultHandler);
PROVIDE(Int082_Handler = DefaultHandler);
PROVIDE(Int083_Handler = DefaultHandler);
PROVIDE(Int084_Handler = DefaultHandler);
PROVIDE(Int085_Handler = DefaultHandler);
PROVIDE(Int086_Handler = DefaultHandler);
PROVIDE(Int087_Handler = DefaultHandler);
PROVIDE(Int088_Handler = DefaultHandler);
PROVIDE(Int089_Handler = DefaultHandler);
PROVIDE(Int090_Handler = DefaultHandler);
PROVIDE(Int091_Handler = DefaultHandler);
PROVIDE(Int092_Handler = DefaultHandler);
PROVIDE(Int093_Handler = DefaultHandler);
PROVIDE(Int094_Handler = DefaultHandler);
PROVIDE(Int095_Handler = DefaultHandler);
PROVIDE(Int096_Handler = DefaultHandler);
PROVIDE(Int097_Handler = DefaultHandler);
PROVIDE(Int098_Handler = DefaultHandler);
PROVIDE(Int099_Handler = DefaultHandler);
PROVIDE(Int100_Handler = DefaultHandler);
PROVIDE(Int101_Handler = DefaultHandler);
PROVIDE(Int102_Handler = DefaultHandler);
PROVIDE(Int103_Handler = DefaultHandler);
PROVIDE(Int104_Handler = DefaultHandler);
PROVIDE(Int105_Handler = DefaultHandler);
PROVIDE(Int106_Handler = DefaultHandler);
PROVIDE(Int107_Handler = DefaultHandler);
PROVIDE(Int108_Handler = DefaultHandler);
PROVIDE(Int109_Handler = DefaultHandler);
PROVIDE(Int110_Handler = DefaultHandler);
PROVIDE(Int111_Handler = DefaultHandler);
PROVIDE(Int112_Handler = DefaultHandler);
PROVIDE(Int113_Handler = DefaultHandler);
PROVIDE(Int114_Handler = DefaultHandler);
PROVIDE(Int115_Handler = DefaultHandler);
PROVIDE(Int116_Handler = DefaultHandler);
PROVIDE(Int117_Handler = DefaultHandler);
PROVIDE(Int118_Handler = DefaultHandler);
PROVIDE(Int119_Handler = DefaultHandler);
PROVIDE(Int120_Handler = DefaultHandler);
PROVIDE(Int121_Handler = DefaultHandler);
PROVIDE(Int122_Handler = DefaultHandler);
PROVIDE(Int123_Handler = DefaultHandler);
PROVIDE(Int124_Handler = DefaultHandler);
PROVIDE(Int125_Handler = DefaultHandler);
PROVIDE(Int126_Handler = DefaultHandler);
PROVIDE(Int127_Handler = DefaultHandler);
PROVIDE(Int128_Handler = DefaultHandler);
PROVIDE(Int129_Handler = DefaultHandler);
PROVIDE(Int130_Handler = DefaultHandler);
PROVIDE(Int131_Handler = DefaultHandler);
PROVIDE(Int132_Handler = DefaultHandler);
PROVIDE(Int133_Handler = DefaultHandler);
PROVIDE(Int134_Handler = DefaultHandler);
PROVIDE(Int135_Handler = DefaultHandler);
PROVIDE(Int136_Handler = DefaultHandler);
PROVIDE(Int137_Handler = DefaultHandler);
PROVIDE(Int138_Handler = DefaultHandler);
PROVIDE(Int139_Handler = DefaultHandler);
PROVIDE(Int140_Handler = DefaultHandler);
PROVIDE(Int141_Handler = DefaultHandler);
PROVIDE(Int142_Handler = DefaultHandler);
```

Also add to `src/lib.rs` (or a separate `src/interrupt.rs` re-exported from `lib.rs`) a Rust enum for the NVIC interrupt numbers, since `svd2rust` won't generate one:

```rust
#[cfg(feature = "rt")]
extern "C" {
    fn Int000_Handler();
    fn Int001_Handler();
    // ... (all 143)
    fn Int142_Handler();
}

#[cfg(feature = "rt")]
#[doc(hidden)]
#[link_section = ".vector_table.interrupts"]
#[no_mangle]
pub static __INTERRUPTS: [unsafe extern "C" fn(); 143] = [
    Int000_Handler,
    Int001_Handler,
    // ... (all 143)
    Int142_Handler,
];

#[derive(Copy, Clone, Debug, PartialEq, Eq)]
#[repr(u16)]
pub enum Interrupt {
    INT000 = 0,
    INT001 = 1,
    INT002 = 2,
    // ... (all 143)
    INT142 = 142,
}

unsafe impl cortex_m::interrupt::InterruptNumber for Interrupt {
    #[inline(always)]
    fn number(self) -> u16 {
        self as u16
    }
}
```

Generate this enum programmatically — write a short script or use a macro. The full 143-entry enum + vector table + `device.x` must be consistent.

- [x] **Step 5: Add interrupt source constants**

Create `embassy/hc32f460-pac/src/interrupt_source.rs` with INTC event source IDs (the numbers written to SEL registers). These come from the Zephyr DTS `interrupt-sources` properties and the HDSC reference manual:

```rust
/// INTC interrupt source IDs for SEL register mapping.
/// Write these to INTC.SELn to route a peripheral interrupt to NVIC line n.
pub mod source {
    // USART
    pub const USART1_EI:  u32 = 278;
    pub const USART1_RI:  u32 = 279;
    pub const USART1_TI:  u32 = 280;
    pub const USART1_TCI: u32 = 281;
    pub const USART2_EI:  u32 = 282;
    pub const USART2_RI:  u32 = 283;
    pub const USART2_TI:  u32 = 284;
    pub const USART2_TCI: u32 = 285;
    pub const USART3_EI:  u32 = 286;
    pub const USART3_RI:  u32 = 287;
    pub const USART3_TI:  u32 = 288;
    pub const USART3_TCI: u32 = 289;
    pub const USART4_EI:  u32 = 290;
    pub const USART4_RI:  u32 = 291;
    pub const USART4_TI:  u32 = 292;
    pub const USART4_TCI: u32 = 293;

    // SPI
    pub const SPI1_SPRI: u32 = 299;
    pub const SPI1_SPTI: u32 = 300;
    pub const SPI1_SPEI: u32 = 303;
    pub const SPI1_SPII: u32 = 301;
    pub const SPI3_SPRI: u32 = 311;
    pub const SPI3_SPTI: u32 = 312;
    pub const SPI3_SPEI: u32 = 315;
    pub const SPI3_SPII: u32 = 313;

    // I2C
    pub const I2C1_RXI:  u32 = 320;
    pub const I2C1_TXI:  u32 = 321;
    pub const I2C1_TEI:  u32 = 322;
    pub const I2C1_EEI:  u32 = 323;
    pub const I2C3_RXI:  u32 = 336;
    pub const I2C3_TXI:  u32 = 337;
    pub const I2C3_TEI:  u32 = 338;
    pub const I2C3_EEI:  u32 = 339;

    // DMA1
    pub const DMA1_TC0:  u32 = 32;
    pub const DMA1_TC1:  u32 = 33;
    pub const DMA1_TC2:  u32 = 34;
    pub const DMA1_TC3:  u32 = 35;
    pub const DMA1_BTC0: u32 = 36;
    pub const DMA1_BTC1: u32 = 37;
    pub const DMA1_BTC2: u32 = 38;
    pub const DMA1_BTC3: u32 = 39;
    pub const DMA1_ERR:  u32 = 40;

    // DMA2
    pub const DMA2_TC0:  u32 = 41;
    pub const DMA2_TC1:  u32 = 42;
    pub const DMA2_TC2:  u32 = 43;
    pub const DMA2_TC3:  u32 = 44;
    pub const DMA2_BTC0: u32 = 45;
    pub const DMA2_BTC1: u32 = 46;
    pub const DMA2_BTC2: u32 = 47;
    pub const DMA2_BTC3: u32 = 48;
    pub const DMA2_ERR:  u32 = 49;

    // TimerA (for time driver)
    pub const TMRA1_OVF: u32 = 237;
    pub const TMRA1_UDF: u32 = 238;
    pub const TMRA1_CMP: u32 = 239;
    pub const TMRA2_OVF: u32 = 243;
    pub const TMRA2_UDF: u32 = 244;
    pub const TMRA2_CMP: u32 = 245;

    // EXTI (lines 0-15, used for shared IRQ 128)
    pub const EXTI_LINE0:  u32 = 0;
    pub const EXTI_LINE1:  u32 = 1;
    pub const EXTI_LINE2:  u32 = 2;
    pub const EXTI_LINE3:  u32 = 3;
    pub const EXTI_LINE4:  u32 = 4;
    pub const EXTI_LINE5:  u32 = 5;
    pub const EXTI_LINE6:  u32 = 6;
    pub const EXTI_LINE7:  u32 = 7;
    pub const EXTI_LINE8:  u32 = 8;
    pub const EXTI_LINE9:  u32 = 9;
    pub const EXTI_LINE10: u32 = 10;
    pub const EXTI_LINE11: u32 = 11;
    pub const EXTI_LINE12: u32 = 12;
    pub const EXTI_LINE13: u32 = 13;
    pub const EXTI_LINE14: u32 = 14;
    pub const EXTI_LINE15: u32 = 15;

    // DMA trigger source IDs (for AOS register)
    pub const DMA_TRIG_SPI1_RX: u32 = 299;
    pub const DMA_TRIG_SPI1_TX: u32 = 300;
    pub const DMA_TRIG_SPI3_RX: u32 = 311;
    pub const DMA_TRIG_SPI3_TX: u32 = 312;
    pub const DMA_TRIG_USART1_RX: u32 = 279;
    pub const DMA_TRIG_USART1_TX: u32 = 280;
    pub const DMA_TRIG_I2S3_RX: u32 = 311;
    pub const DMA_TRIG_I2S3_TX: u32 = 312;
}
```

Re-export from `lib.rs`: `pub mod interrupt_source;`

Complete the source IDs by cross-referencing `hdsc/dts/arm/hdsc/f4/hc32f460.dtsi` (the `interrupt-sources` properties) and the DMA slot table in `hdsc/drivers/dma/dma_hc32.c`. The values above are representative — verify all against the DTS.

- [x] **Step 6: Build the PAC and fix any issues**

```bash
cd embassy/hc32f460-pac
cargo build --target thumbv7em-none-eabi
```

Expected: clean build. If `svd2rust` generated code with warnings, fix them. Common issues:
- Missing `#![no_std]` attribute (svd2rust should add it)
- `device.x` not found — add `build.rs` to copy it:

Create `embassy/hc32f460-pac/build.rs`:

```rust
use std::env;
use std::fs;
use std::path::PathBuf;

fn main() {
    let out_dir = PathBuf::from(env::var("OUT_DIR").unwrap());
    fs::copy("device.x", out_dir.join("device.x")).unwrap();
    println!("cargo:rustc-link-search={}", out_dir.display());
    println!("cargo:rerun-if-changed=device.x");
}
```

- [x] **Step 7: Commit PAC crate**

```bash
cd embassy
git add hc32f460-pac/
git commit -m "feat(pac): generate hc32f460-pac from SVD with interrupt vectors and source IDs"
```

---

### Task 2: Create `embassy-hdsc` crate scaffold

**Files:**
- Create: `embassy/embassy-hdsc/Cargo.toml`
- Create: `embassy/embassy-hdsc/src/lib.rs`
- Create: `embassy/embassy-hdsc/src/fmt.rs`
- Create: `embassy/embassy-hdsc/build.rs`

- [x] **Step 1: Create directory structure**

```bash
mkdir -p embassy/embassy-hdsc/src/chips
mkdir -p embassy/embassy-hdsc/src/usart
mkdir -p embassy/embassy-hdsc/src/spi
mkdir -p embassy/embassy-hdsc/src/i2c
mkdir -p embassy/embassy-hdsc/src/flash
mkdir -p embassy/embassy-hdsc/src/timer
```

- [x] **Step 2: Write `Cargo.toml`**

Create `embassy/embassy-hdsc/Cargo.toml`:

```toml
[package]
name = "embassy-hdsc"
version = "0.1.0"
edition = "2021"
license = "MIT OR Apache-2.0"
description = "Embassy HAL for HDSC HC32F460 microcontrollers"

[dependencies]
hc32f460-pac = { path = "../hc32f460-pac", features = ["rt"] }
cortex-m = { version = "0.7", features = ["critical-section-single-core", "inline-asm"] }
cortex-m-rt = { version = "0.7", features = ["device"] }
critical-section = "1.2"
embassy-sync = { path = "../embassy-sync" }
embassy-time = { path = "../embassy-time", optional = true }
embassy-time-driver = { path = "../embassy-time-driver", optional = true, features = ["tick-hz-1_000_000"] }
embassy-time-queue-utils = { path = "../embassy-time-queue-utils", optional = true }
embassy-futures = { path = "../embassy-futures" }
embassy-hal-internal = { path = "../embassy-hal-internal", features = ["cortex-m", "prio-bits-4"] }
embassy-embedded-hal = { path = "../embassy-embedded-hal" }
embedded-hal = "1.0"
embedded-hal-async = "1.0"
embedded-hal-nb = "1.0"
embedded-io = "0.7"
embedded-io-async = "0.7"
embedded-storage = "0.3"
defmt = { version = "1.0", optional = true }

[features]
default = ["rt", "hc32f460"]
rt = []

# Chip selection (exactly one required)
hc32f460 = []

# Time driver
time = ["dep:embassy-time", "embassy-embedded-hal/time"]
_time-driver = ["dep:embassy-time-driver", "time", "dep:embassy-time-queue-utils"]
time-driver-timera1 = ["_time-driver"]

# Logging
defmt = ["dep:defmt", "embassy-sync/defmt", "embassy-hal-internal/defmt"]

# PAC re-export
unstable-pac = []

# Boot mode
mcuboot = []
```

- [x] **Step 3: Write `build.rs`**

Create `embassy/embassy-hdsc/build.rs`:

```rust
use std::env;
use std::fs;
use std::path::PathBuf;

fn main() {
    let out_dir = PathBuf::from(env::var("OUT_DIR").unwrap());

    let chip = if cfg!(feature = "hc32f460") {
        "hc32f460"
    } else {
        panic!("No chip feature selected. Enable exactly one of: hc32f460");
    };

    // Memory layout
    let (flash_origin, flash_size) = if cfg!(feature = "mcuboot") {
        (0x0000_8000u32, 224 * 1024u32) // MCUBoot slot0
    } else {
        (0x0000_0000u32, 512 * 1024u32) // Standalone HC32F460XE
    };
    let ram_origin: u32 = 0x1FFF_8000;
    let ram_size: u32 = 192 * 1024;

    let memory_x = format!(
        r#"MEMORY
{{
    FLASH : ORIGIN = 0x{flash_origin:08X}, LENGTH = {flash_size}
    RAM   : ORIGIN = 0x{ram_origin:08X}, LENGTH = {ram_size}
}}"#
    );
    fs::write(out_dir.join("memory.x"), memory_x).unwrap();
    println!("cargo:rustc-link-search={}", out_dir.display());

    // Peripheral cfg flags
    println!("cargo:rustc-cfg=usart");
    println!("cargo:rustc-cfg=spi");
    println!("cargo:rustc-cfg=i2c");
    println!("cargo:rustc-cfg=dma");
    println!("cargo:rustc-cfg=i2s");
    println!("cargo:rustc-cfg=flash_peripheral");
    println!("cargo:rustc-cfg=timera");
    println!("cargo:rustc-cfg=wdt");
    println!("cargo:rustc-cfg=trng");
    println!("cargo:rustc-cfg=exti");
    println!("cargo:rustc-cfg=adc");

    println!("cargo:rustc-cfg={chip}");
    println!("cargo:rerun-if-changed=build.rs");
}
```

**Note:** The `cfg!()` macro in `build.rs` checks the *host* features. For cross-compilation targets, use `env::var("CARGO_FEATURE_HC32F460")` instead:

```rust
let is_hc32f460 = env::var("CARGO_FEATURE_HC32F460").is_ok();
let is_mcuboot = env::var("CARGO_FEATURE_MCUBOOT").is_ok();

if !is_hc32f460 {
    panic!("No chip feature selected. Enable exactly one of: hc32f460");
}

let (flash_origin, flash_size) = if is_mcuboot {
    (0x0000_8000u32, 224 * 1024u32)
} else {
    (0x0000_0000u32, 512 * 1024u32)
};
```

- [x] **Step 4: Write `src/fmt.rs`**

Copy the defmt/log abstraction from `embassy-mcxa/src/fmt.rs` (or `embassy-stm32/src/fmt.rs`). This provides `trace!`, `debug!`, `info!`, `warn!`, `error!` macros that dispatch to `defmt` or `log` depending on features:

```rust
#![macro_use]

#[cfg(all(feature = "defmt", feature = "log"))]
compile_error!("You may not enable both `defmt` and `log` features.");

#[collapse_debuginfo(yes)]
macro_rules! trace {
    ($($arg:tt)*) => {
        #[cfg(feature = "defmt")]
        ::defmt::trace!($($arg)*);
        #[cfg(feature = "log")]
        ::log::trace!($($arg)*);
    };
}

#[collapse_debuginfo(yes)]
macro_rules! debug {
    ($($arg:tt)*) => {
        #[cfg(feature = "defmt")]
        ::defmt::debug!($($arg)*);
        #[cfg(feature = "log")]
        ::log::debug!($($arg)*);
    };
}

#[collapse_debuginfo(yes)]
macro_rules! info {
    ($($arg:tt)*) => {
        #[cfg(feature = "defmt")]
        ::defmt::info!($($arg)*);
        #[cfg(feature = "log")]
        ::log::info!($($arg)*);
    };
}

#[collapse_debuginfo(yes)]
macro_rules! warn {
    ($($arg:tt)*) => {
        #[cfg(feature = "defmt")]
        ::defmt::warn!($($arg)*);
        #[cfg(feature = "log")]
        ::log::warn!($($arg)*);
    };
}

#[collapse_debuginfo(yes)]
macro_rules! error {
    ($($arg:tt)*) => {
        #[cfg(feature = "defmt")]
        ::defmt::error!($($arg)*);
        #[cfg(feature = "log")]
        ::log::error!($($arg)*);
    };
}
```

- [x] **Step 5: Write initial `src/lib.rs`**

Create `embassy/embassy-hdsc/src/lib.rs`:

```rust
#![no_std]
#![allow(async_fn_in_trait)]

// Ensure exactly one chip is selected
#[cfg(not(hc32f460))]
compile_error!("No chip feature selected. Enable exactly one of: hc32f460");

#[macro_use]
mod fmt;

#[cfg(feature = "unstable-pac")]
pub use hc32f460_pac as pac;
#[cfg(not(feature = "unstable-pac"))]
pub(crate) use hc32f460_pac as pac;

pub mod chips;

#[cfg(hc32f460)]
pub use chips::hc32f460::{init, interrupt, Peripherals};

pub mod rcc;
pub mod gpio;

/// Top-level configuration passed to `init()`.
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

/// Re-export bind_interrupts macro.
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
```

- [x] **Step 6: Build and verify**

```bash
cd embassy/embassy-hdsc
cargo check --target thumbv7em-none-eabi
```

Expected: fails because `chips::hc32f460`, `rcc`, `gpio` modules don't exist yet. That's fine — this validates the Cargo.toml and build.rs. Proceed to Task 3.

- [x] **Step 7: Commit scaffold**

```bash
cd embassy
git add embassy-hdsc/
git commit -m "feat(hdsc): create embassy-hdsc crate scaffold with build.rs, Cargo.toml, lib.rs"
```

---

### Task 3: Chip definition — `chips/hc32f460.rs`

**Files:**
- Create: `embassy/embassy-hdsc/src/chips/mod.rs`
- Create: `embassy/embassy-hdsc/src/chips/hc32f460.rs`

- [x] **Step 1: Write `chips/mod.rs`**

Create `embassy/embassy-hdsc/src/chips/mod.rs`:

```rust
#[cfg(hc32f460)]
pub mod hc32f460;
```

- [x] **Step 2: Write `chips/hc32f460.rs` with peripherals and interrupts**

Create `embassy/embassy-hdsc/src/chips/hc32f460.rs`. This mirrors `embassy-mcxa/src/chips/mcxa2xx.rs`:

```rust
use crate::pac;

embassy_hal_internal::peripherals! {
    // GPIO Port A (16 pins)
    PA0, PA1, PA2, PA3, PA4, PA5, PA6, PA7,
    PA8, PA9, PA10, PA11, PA12, PA13, PA14, PA15,
    // GPIO Port B
    PB0, PB1, PB2, PB3, PB4, PB5, PB6, PB7,
    PB8, PB9, PB10, PB11, PB12, PB13, PB14, PB15,
    // GPIO Port C
    PC0, PC1, PC2, PC3, PC4, PC5, PC6, PC7,
    PC8, PC9, PC10, PC11, PC12, PC13, PC14, PC15,
    // GPIO Port D
    PD0, PD1, PD2, PD3, PD4, PD5, PD6, PD7,
    PD8, PD9, PD10, PD11, PD12, PD13, PD14, PD15,
    // GPIO Port E
    PE0, PE1, PE2, PE3, PE4, PE5, PE6, PE7,
    PE8, PE9, PE10, PE11, PE12, PE13, PE14, PE15,
    // GPIO Port H (only pins 0–2)
    PH0, PH1, PH2,

    // USART
    USART1, USART2, USART3, USART4,

    // SPI
    SPI1, SPI3,

    // I2C
    I2C1, I2C3,

    // I2S
    I2S1, I2S2, I2S3, I2S4,

    // DMA channels
    DMA1_CH0, DMA1_CH1, DMA1_CH2, DMA1_CH3,
    DMA2_CH0, DMA2_CH1, DMA2_CH2, DMA2_CH3,

    // Timers
    TIMERA1, TIMERA2, TIMERA3, TIMERA4, TIMERA5, TIMERA6,

    // Other peripherals
    RTC,
    RNG,
    FLASH,
    WDT,
    SWDT,
    ADC1, ADC2,
    CRC,
}

embassy_hal_internal::interrupt_mod!(
    INT000, INT001, INT002, INT003, INT004, INT005, INT006, INT007,
    INT008, INT009, INT010, INT011, INT012, INT013, INT014, INT015,
    INT016, INT017, INT018, INT019, INT020, INT021, INT022, INT023,
    INT024, INT025, INT026, INT027, INT028, INT029, INT030, INT031,
    INT032, INT033, INT034, INT035, INT036, INT037, INT038, INT039,
    INT040, INT041, INT042, INT043, INT044, INT045, INT046, INT047,
    INT048, INT049, INT050, INT051, INT052, INT053, INT054, INT055,
    INT056, INT057, INT058, INT059, INT060, INT061, INT062, INT063,
    INT064, INT065, INT066, INT067, INT068, INT069, INT070, INT071,
    INT072, INT073, INT074, INT075, INT076, INT077, INT078, INT079,
    INT080, INT081, INT082, INT083, INT084, INT085, INT086, INT087,
    INT088, INT089, INT090, INT091, INT092, INT093, INT094, INT095,
    INT096, INT097, INT098, INT099, INT100, INT101, INT102, INT103,
    INT104, INT105, INT106, INT107, INT108, INT109, INT110, INT111,
    INT112, INT113, INT114, INT115, INT116, INT117, INT118, INT119,
    INT120, INT121, INT122, INT123, INT124, INT125, INT126, INT127,
    INT128, INT129, INT130, INT131, INT132, INT133, INT134, INT135,
    INT136, INT137, INT138, INT139, INT140, INT141, INT142,
);

/// Initialize the HC32F460 and return peripheral singletons.
pub fn init(config: crate::Config) -> Peripherals {
    let p = Peripherals::take();

    crate::rcc::init(config.rcc);

    unsafe { cortex_m::interrupt::enable() };

    p
}
```

**Important compatibility note:** The `interrupt_mod!` macro expects the interrupt names to match the PAC's `Interrupt` enum variants exactly. Ensure the PAC enum uses `INT000`..`INT142` (matching the names passed here). If `svd2rust` generated different names, align them.

- [x] **Step 3: Build check**

```bash
cd embassy/embassy-hdsc
cargo check --target thumbv7em-none-eabi
```

Expected: errors about missing `rcc` and `gpio` modules (they're declared in `lib.rs` but not created yet). Proceed to Task 4.

- [x] **Step 4: Commit**

```bash
cd embassy
git add embassy-hdsc/src/chips/
git commit -m "feat(hdsc): add hc32f460 chip definition with peripherals and interrupt vectors"
```

---

### Task 4: INTC — Interrupt controller module

**Files:**
- Create: `embassy/embassy-hdsc/src/intc.rs`
- Modify: `embassy/embassy-hdsc/src/lib.rs` — add `pub mod intc;`

The INTC module manages the HC32F460's unique interrupt multiplexer. It writes SEL registers (for 1:1 IRQ mapping on lines 0–127) and VSSEL registers (for shared bitmask mapping on lines 128–143).

- [x] **Step 1: Write `src/intc.rs`**

Create `embassy/embassy-hdsc/src/intc.rs`:

```rust
use crate::pac;

const INTC_BASE: u32 = 0x4005_1000;
const SEL_OFFSET: u32 = 0x005C;

/// Write an INTC SEL register to map NVIC IRQ `irq` to peripheral source `source`.
/// Used for IRQ lines 0–127 (1:1 mapping).
///
/// # Safety
/// Caller must ensure `irq` is in range 0..=127 and `source` is a valid INTC source ID.
pub unsafe fn irq_register(irq: u16, source: u32) {
    let sel_addr = (INTC_BASE + SEL_OFFSET + 4 * (irq as u32)) as *mut u32;
    core::ptr::write_volatile(sel_addr, source);
}

/// Read the current SEL register value for NVIC IRQ `irq`.
///
/// # Safety
/// Caller must ensure `irq` is in range 0..=142.
pub unsafe fn irq_read_sel(irq: u16) -> u32 {
    let sel_addr = (INTC_BASE + SEL_OFFSET + 4 * (irq as u32)) as *const u32;
    core::ptr::read_volatile(sel_addr)
}

/// Register a shared IRQ (lines 128–143). Sets bits in the SEL/VSSEL register
/// corresponding to the given source lines.
///
/// # Safety
/// Caller must ensure `irq` is in range 128..=142 and `sources` are valid bit positions.
pub unsafe fn irq_register_shared(irq: u16, sources: &[u32]) {
    let mut reg = irq_read_sel(irq);
    let start = ((irq as u32) - 128) * 32;
    for &src in sources {
        let bit = src - start;
        reg |= 1 << bit;
    }
    let sel_addr = (INTC_BASE + SEL_OFFSET + 4 * (irq as u32)) as *mut u32;
    core::ptr::write_volatile(sel_addr, reg);
}

/// Clear all INTC SEL registers (set to 0 = no source mapped).
pub fn clear_all() {
    for irq in 0..=142u16 {
        unsafe {
            let sel_addr = (INTC_BASE + SEL_OFFSET + 4 * (irq as u32)) as *mut u32;
            core::ptr::write_volatile(sel_addr, 0);
        }
    }
}

/// EXTI shared IRQ number (NVIC line 128 used for external interrupts).
pub const EXTI_IRQ: u16 = 128;

/// Enable an EXTI line on the shared IRQ 128.
/// `line` is 0–15.
pub fn exti_enable(line: u8) {
    unsafe {
        let reg = irq_read_sel(EXTI_IRQ);
        let sel_addr = (INTC_BASE + SEL_OFFSET + 4 * (EXTI_IRQ as u32)) as *mut u32;
        core::ptr::write_volatile(sel_addr, reg | (1 << line));
    }
}

/// Disable an EXTI line on the shared IRQ 128.
pub fn exti_disable(line: u8) {
    unsafe {
        let reg = irq_read_sel(EXTI_IRQ);
        let sel_addr = (INTC_BASE + SEL_OFFSET + 4 * (EXTI_IRQ as u32)) as *mut u32;
        core::ptr::write_volatile(sel_addr, reg & !(1 << line));
    }
}
```

- [x] **Step 2: Add module to `lib.rs`**

In `embassy/embassy-hdsc/src/lib.rs`, add after `pub mod gpio;`:

```rust
pub mod intc;
```

- [x] **Step 3: Commit**

```bash
cd embassy
git add embassy-hdsc/src/intc.rs embassy-hdsc/src/lib.rs
git commit -m "feat(hdsc): add INTC interrupt controller module with SEL/VSSEL mapping"
```

---

### Task 5: RCC — Clock configuration module

**Files:**
- Create: `embassy/embassy-hdsc/src/rcc.rs`

Reference: `hdsc/drivers/clock_control/clock_control_hdsc_hc32.c`, `hdsc/soc/hdsc/hc32/hc32f4xx/ll/hc32f460_clk_ll.h`, `hdsc/soc/hdsc/hc32/hc32f4xx/soc.c`

- [x] **Step 1: Write `src/rcc.rs` with types**

Create `embassy/embassy-hdsc/src/rcc.rs`:

```rust
use core::sync::atomic::{AtomicU32, Ordering};

/// Stored clock frequencies after init, accessible by drivers.
static HCLK_FREQ: AtomicU32 = AtomicU32::new(0);
static PCLK0_FREQ: AtomicU32 = AtomicU32::new(0);
static PCLK1_FREQ: AtomicU32 = AtomicU32::new(0);
static PCLK2_FREQ: AtomicU32 = AtomicU32::new(0);
static PCLK3_FREQ: AtomicU32 = AtomicU32::new(0);
static PCLK4_FREQ: AtomicU32 = AtomicU32::new(0);
static EXCLK_FREQ: AtomicU32 = AtomicU32::new(0);
static SYSCLK_FREQ: AtomicU32 = AtomicU32::new(0);

#[derive(Clone, Copy, Debug)]
pub enum SysclkSource {
    Hsi,
    Hse,
    Mpll,
}

#[derive(Clone, Copy, Debug)]
pub struct PllConfig {
    pub m: u8,  // Input divider (1-based: actual divider = m)
    pub n: u16, // Multiplier (1-based)
    pub p: u8,  // Output divider P (1-based)
    pub q: u8,  // Output divider Q (1-based)
    pub r: u8,  // Output divider R (1-based)
}

#[derive(Clone, Copy, Debug)]
#[repr(u8)]
pub enum Prescaler {
    Div1 = 0,
    Div2 = 1,
    Div4 = 2,
    Div8 = 3,
    Div16 = 4,
    Div32 = 5,
    Div64 = 6,
}

impl Prescaler {
    pub fn divisor(self) -> u32 {
        1 << (self as u32)
    }
}

#[derive(Clone, Debug)]
pub struct Config {
    pub hse_frequency: Option<u32>,
    pub mpll: Option<PllConfig>,
    pub upll: Option<PllConfig>,
    pub sysclk_source: SysclkSource,
    pub hclk_prescaler: Prescaler,
    pub pclk0_prescaler: Prescaler,
    pub pclk1_prescaler: Prescaler,
    pub pclk2_prescaler: Prescaler,
    pub pclk3_prescaler: Prescaler,
    pub pclk4_prescaler: Prescaler,
    pub exclk_prescaler: Prescaler,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            hse_frequency: Some(8_000_000),
            mpll: Some(PllConfig { m: 1, n: 50, p: 2, q: 2, r: 2 }),
            upll: None,
            sysclk_source: SysclkSource::Mpll,
            hclk_prescaler: Prescaler::Div1,
            pclk0_prescaler: Prescaler::Div1,
            pclk1_prescaler: Prescaler::Div2,
            pclk2_prescaler: Prescaler::Div4,
            pclk3_prescaler: Prescaler::Div4,
            pclk4_prescaler: Prescaler::Div2,
            exclk_prescaler: Prescaler::Div2,
        }
    }
}

// SYSREG base addresses
const SYSREG_BASE: u32 = 0x4005_4000;
const CMU_CKSWR: u32 = SYSREG_BASE + 0x0000; // Clock source switch register
const CMU_SCFGR: u32 = SYSREG_BASE + 0x000C; // Prescaler config
const CMU_PLLCFGR: u32 = SYSREG_BASE + 0x0020; // PLL config
const CMU_XTALCFGR: u32 = SYSREG_BASE + 0x0024; // XTAL config
const CMU_XTALCR: u32 = SYSREG_BASE + 0x0010; // XTAL control
const CMU_PLLCR: u32 = SYSREG_BASE + 0x0028; // PLL control

// FCG (peripheral clock gating) base
const FCG0: u32 = 0x4004_8000;
const FCG1: u32 = 0x4004_8004;
const FCG2: u32 = 0x4004_8008;
const FCG3: u32 = 0x4004_800C;
const FCG0PC: u32 = 0x4004_8010; // FCG0 protect control

// EFM (flash controller)
const EFM_BASE: u32 = 0x4001_0000; // Actual base from SVD — verify
const EFM_FAPRT: u32 = EFM_BASE + 0x00; // Access protect
const EFM_FRMC: u32 = EFM_BASE + 0x08; // Read mode config (latency + cache)

// SRAM controller
const SRAMC_BASE: u32 = 0x4005_0800;
const SRAMC_WTCR: u32 = SRAMC_BASE + 0x04; // Wait cycle register

/// Unlock FCG0 writes. Magic value from LL headers.
unsafe fn fcg0_unlock() {
    core::ptr::write_volatile(FCG0PC as *mut u32, 0xA501_0001);
}

/// Lock FCG0 writes.
unsafe fn fcg0_lock() {
    core::ptr::write_volatile(FCG0PC as *mut u32, 0xA501_0000);
}

/// Unlock EFM registers.
unsafe fn efm_unlock() {
    core::ptr::write_volatile(EFM_FAPRT as *mut u32, 0x0123);
    core::ptr::write_volatile(EFM_FAPRT as *mut u32, 0x3210);
}

/// Lock EFM registers.
unsafe fn efm_lock() {
    core::ptr::write_volatile(EFM_FAPRT as *mut u32, 0x0000);
}

/// Enable a peripheral clock by clearing its bit in FCGx.
/// `fcg_reg` is the FCG register address, `bit_mask` is the enable bit(s).
pub fn enable_peripheral(fcg_reg: u32, bit_mask: u32) {
    unsafe {
        if fcg_reg == FCG0 {
            fcg0_unlock();
        }
        let val = core::ptr::read_volatile(fcg_reg as *const u32);
        core::ptr::write_volatile(fcg_reg as *mut u32, val & !bit_mask);
        if fcg_reg == FCG0 {
            fcg0_lock();
        }
    }
}

/// Disable a peripheral clock by setting its bit in FCGx.
pub fn disable_peripheral(fcg_reg: u32, bit_mask: u32) {
    unsafe {
        if fcg_reg == FCG0 {
            fcg0_unlock();
        }
        let val = core::ptr::read_volatile(fcg_reg as *const u32);
        core::ptr::write_volatile(fcg_reg as *mut u32, val | bit_mask);
        if fcg_reg == FCG0 {
            fcg0_lock();
        }
    }
}

pub fn hclk_freq() -> u32 { HCLK_FREQ.load(Ordering::Relaxed) }
pub fn pclk1_freq() -> u32 { PCLK1_FREQ.load(Ordering::Relaxed) }
pub fn sysclk_freq() -> u32 { SYSCLK_FREQ.load(Ordering::Relaxed) }

/// Full clock initialization. Called from `chips::hc32f460::init()`.
pub(crate) fn init(config: Config) {
    unsafe {
        // 1. SRAM wait cycles (for 200 MHz operation)
        let wtcr = core::ptr::read_volatile(SRAMC_WTCR as *const u32);
        core::ptr::write_volatile(SRAMC_WTCR as *mut u32, wtcr | 0x77); // SRAM0/1/2/HS wait

        // 2. Flash latency (5 wait states for 200 MHz) + cache enable
        efm_unlock();
        let frmc = core::ptr::read_volatile(EFM_FRMC as *const u32);
        // Set FLWT = 5 (bits [3:0]), enable ICACHE + DCACHE
        let frmc = (frmc & !0x0F) | 5;
        core::ptr::write_volatile(EFM_FRMC as *mut u32, frmc | (1 << 16) | (1 << 17));
        efm_lock();

        // 3. Enable AOS clock (FCG0 bit 17)
        enable_peripheral(FCG0, 1 << 17);

        // 4. Configure HSE if requested
        let pll_source_freq = if let Some(hse_freq) = config.hse_frequency {
            // Enable HSE oscillator
            let xcfgr = core::ptr::read_volatile(CMU_XTALCFGR as *const u32);
            core::ptr::write_volatile(CMU_XTALCFGR as *mut u32, xcfgr | 0x01); // SUPDRV based on freq
            core::ptr::write_volatile(CMU_XTALCR as *mut u32, 0x00); // Enable XTAL (0 = on)
            // Wait for HSE stable
            for _ in 0..10000 { cortex_m::asm::nop(); }
            hse_freq
        } else {
            16_000_000 // HSI default
        };

        // 5. Configure MPLL
        let sysclk = if let Some(pll) = config.mpll {
            let pllcfgr = ((pll.m as u32 - 1) << 0)
                | ((pll.n as u32 - 1) << 8)
                | ((pll.p as u32 - 1) << 20)
                | ((pll.q as u32 - 1) << 24)
                | ((pll.r as u32 - 1) << 28);
            // PLL source: bit 7 of PLLCFGR = 0 for HSE, 1 for HSI
            let src_bit = if config.hse_frequency.is_some() { 0 } else { 1 << 7 };
            core::ptr::write_volatile(CMU_PLLCFGR as *mut u32, pllcfgr | src_bit);
            core::ptr::write_volatile(CMU_PLLCR as *mut u32, 0x00); // Enable PLL (0 = on)
            // Wait for PLL lock
            for _ in 0..20000 { cortex_m::asm::nop(); }

            let vco = (pll_source_freq / pll.m as u32) * pll.n as u32;
            vco / pll.p as u32
        } else {
            pll_source_freq
        };

        // 6. Set bus prescalers BEFORE switching clock source
        let scfgr = ((config.hclk_prescaler as u32) << 0)
            | ((config.exclk_prescaler as u32) << 4)
            | ((config.pclk0_prescaler as u32) << 8)
            | ((config.pclk1_prescaler as u32) << 12)
            | ((config.pclk2_prescaler as u32) << 16)
            | ((config.pclk3_prescaler as u32) << 20)
            | ((config.pclk4_prescaler as u32) << 24);
        core::ptr::write_volatile(CMU_SCFGR as *mut u32, scfgr);

        // 7. Switch system clock source
        let src_val: u32 = match config.sysclk_source {
            SysclkSource::Hsi => 0,
            SysclkSource::Hse => 1,
            SysclkSource::Mpll => 5,
        };
        core::ptr::write_volatile(CMU_CKSWR as *mut u32, src_val);

        // 8. Store computed frequencies
        let hclk = sysclk / config.hclk_prescaler.divisor();
        SYSCLK_FREQ.store(sysclk, Ordering::Relaxed);
        HCLK_FREQ.store(hclk, Ordering::Relaxed);
        PCLK0_FREQ.store(sysclk / config.pclk0_prescaler.divisor(), Ordering::Relaxed);
        PCLK1_FREQ.store(sysclk / config.pclk1_prescaler.divisor(), Ordering::Relaxed);
        PCLK2_FREQ.store(sysclk / config.pclk2_prescaler.divisor(), Ordering::Relaxed);
        PCLK3_FREQ.store(sysclk / config.pclk3_prescaler.divisor(), Ordering::Relaxed);
        PCLK4_FREQ.store(sysclk / config.pclk4_prescaler.divisor(), Ordering::Relaxed);
        EXCLK_FREQ.store(sysclk / config.exclk_prescaler.divisor(), Ordering::Relaxed);
    }
}
```

**Critical validation:** The register addresses and bit layouts above are derived from the Zephyr LL headers (`hc32f460_clk_ll.h`). Before running on hardware, cross-check every address against the SVD-generated PAC (which has the authoritative register map). In particular:
- `CMU_CKSWR` offset within SYSREG block
- `CMU_SCFGR` prescaler bit layout
- `CMU_PLLCFGR` field positions for M/N/P/Q/R
- `EFM_FRMC` latency and cache bits

Where possible, use the PAC's typed register API instead of raw pointer writes. Replace raw addresses with PAC calls once the PAC is confirmed working. For example: `pac::SYSREG.cmu_ckswr().write(|w| ...)`.

- [x] **Step 2: Build check**

```bash
cd embassy/embassy-hdsc
cargo check --target thumbv7em-none-eabi 2>&1 | head -20
```

Expected: may fail on missing `gpio` module. That's next.

- [x] **Step 3: Commit**

```bash
cd embassy
git add embassy-hdsc/src/rcc.rs
git commit -m "feat(hdsc): add RCC clock init with HSE/MPLL, prescalers, FCG gating"
```

---

### Task 6: GPIO module

**Files:**
- Create: `embassy/embassy-hdsc/src/gpio.rs`

Reference: `hdsc/drivers/gpio/gpio_hc32.c`, `hdsc/soc/hdsc/hc32/hc32f4xx/ll/hc32f460_gpio_ll.h`, `embassy-mcxa/src/gpio.rs`

- [x] **Step 1: Write `src/gpio.rs`**

Create `embassy/embassy-hdsc/src/gpio.rs`:

```rust
use core::convert::Infallible;
use embassy_hal_internal::{Peri, PeripheralType};

const PORT_BASE: u32 = 0x4005_3800;
const PORT_STRIDE: u32 = 0x10; // Registers per port in PCR group
const PWPR: u32 = 0x4005_3C00; // GPIO write protect register — verify offset from SVD

/// Port indices A=0, B=1, C=2, D=3, E=4, H=5
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Port {
    A = 0,
    B = 1,
    C = 2,
    D = 3,
    E = 4,
    H = 5,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Pull {
    None,
    Up,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OutputType {
    PushPull,
    OpenDrain,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Mode {
    Input = 0,
    Output = 1,
    Analog = 2,
    AltFunction = 3,
}

/// Unlock GPIO port registers for modification.
#[inline]
fn gpio_unlock() {
    unsafe { core::ptr::write_volatile(PWPR as *mut u16, 0xA501); }
}

/// Lock GPIO port registers.
#[inline]
fn gpio_lock() {
    unsafe { core::ptr::write_volatile(PWPR as *mut u16, 0xA500); }
}

/// Sealed trait for GPIO pin types.
pub(crate) trait SealedPin {
    fn port(&self) -> Port;
    fn pin(&self) -> u8;
}

/// Public GPIO pin trait.
pub trait GpioPin: SealedPin + PeripheralType {
    fn port(&self) -> Port { SealedPin::port(self) }
    fn pin(&self) -> u8 { SealedPin::pin(self) }
}

/// Type-erased GPIO pin.
pub struct AnyPin {
    port: Port,
    pin: u8,
}

impl SealedPin for AnyPin {
    fn port(&self) -> Port { self.port }
    fn pin(&self) -> u8 { self.pin }
}

impl PeripheralType for AnyPin {}
impl GpioPin for AnyPin {}

impl AnyPin {
    pub fn degrade<T: GpioPin>(pin: &T) -> Self {
        Self { port: pin.port(), pin: pin.pin() }
    }
}

macro_rules! impl_pin {
    ($name:ident, $port:expr, $pin:expr) => {
        impl SealedPin for crate::chips::hc32f460::peripherals::$name {
            fn port(&self) -> Port { $port }
            fn pin(&self) -> u8 { $pin }
        }
        impl GpioPin for crate::chips::hc32f460::peripherals::$name {}
    };
}

// Port A pins
impl_pin!(PA0, Port::A, 0); impl_pin!(PA1, Port::A, 1);
impl_pin!(PA2, Port::A, 2); impl_pin!(PA3, Port::A, 3);
impl_pin!(PA4, Port::A, 4); impl_pin!(PA5, Port::A, 5);
impl_pin!(PA6, Port::A, 6); impl_pin!(PA7, Port::A, 7);
impl_pin!(PA8, Port::A, 8); impl_pin!(PA9, Port::A, 9);
impl_pin!(PA10, Port::A, 10); impl_pin!(PA11, Port::A, 11);
impl_pin!(PA12, Port::A, 12); impl_pin!(PA13, Port::A, 13);
impl_pin!(PA14, Port::A, 14); impl_pin!(PA15, Port::A, 15);
// Port B pins
impl_pin!(PB0, Port::B, 0); impl_pin!(PB1, Port::B, 1);
impl_pin!(PB2, Port::B, 2); impl_pin!(PB3, Port::B, 3);
impl_pin!(PB4, Port::B, 4); impl_pin!(PB5, Port::B, 5);
impl_pin!(PB6, Port::B, 6); impl_pin!(PB7, Port::B, 7);
impl_pin!(PB8, Port::B, 8); impl_pin!(PB9, Port::B, 9);
impl_pin!(PB10, Port::B, 10); impl_pin!(PB11, Port::B, 11);
impl_pin!(PB12, Port::B, 12); impl_pin!(PB13, Port::B, 13);
impl_pin!(PB14, Port::B, 14); impl_pin!(PB15, Port::B, 15);
// Port C pins
impl_pin!(PC0, Port::C, 0); impl_pin!(PC1, Port::C, 1);
impl_pin!(PC2, Port::C, 2); impl_pin!(PC3, Port::C, 3);
impl_pin!(PC4, Port::C, 4); impl_pin!(PC5, Port::C, 5);
impl_pin!(PC6, Port::C, 6); impl_pin!(PC7, Port::C, 7);
impl_pin!(PC8, Port::C, 8); impl_pin!(PC9, Port::C, 9);
impl_pin!(PC10, Port::C, 10); impl_pin!(PC11, Port::C, 11);
impl_pin!(PC12, Port::C, 12); impl_pin!(PC13, Port::C, 13);
impl_pin!(PC14, Port::C, 14); impl_pin!(PC15, Port::C, 15);
// Port D pins
impl_pin!(PD0, Port::D, 0); impl_pin!(PD1, Port::D, 1);
impl_pin!(PD2, Port::D, 2); impl_pin!(PD3, Port::D, 3);
impl_pin!(PD4, Port::D, 4); impl_pin!(PD5, Port::D, 5);
impl_pin!(PD6, Port::D, 6); impl_pin!(PD7, Port::D, 7);
impl_pin!(PD8, Port::D, 8); impl_pin!(PD9, Port::D, 9);
impl_pin!(PD10, Port::D, 10); impl_pin!(PD11, Port::D, 11);
impl_pin!(PD12, Port::D, 12); impl_pin!(PD13, Port::D, 13);
impl_pin!(PD14, Port::D, 14); impl_pin!(PD15, Port::D, 15);
// Port E pins
impl_pin!(PE0, Port::E, 0); impl_pin!(PE1, Port::E, 1);
impl_pin!(PE2, Port::E, 2); impl_pin!(PE3, Port::E, 3);
impl_pin!(PE4, Port::E, 4); impl_pin!(PE5, Port::E, 5);
impl_pin!(PE6, Port::E, 6); impl_pin!(PE7, Port::E, 7);
impl_pin!(PE8, Port::E, 8); impl_pin!(PE9, Port::E, 9);
impl_pin!(PE10, Port::E, 10); impl_pin!(PE11, Port::E, 11);
impl_pin!(PE12, Port::E, 12); impl_pin!(PE13, Port::E, 13);
impl_pin!(PE14, Port::E, 14); impl_pin!(PE15, Port::E, 15);
// Port H pins (only 0–2)
impl_pin!(PH0, Port::H, 0); impl_pin!(PH1, Port::H, 1);
impl_pin!(PH2, Port::H, 2);

/// PCR (Pin Configuration Register) address for a given port/pin.
/// HC32F460 PORT register layout from SVD: PORT base 0x40053800.
/// PCRxy registers: base + port_offset + pin*4
/// Port offsets: A=0x000, B=0x040, C=0x080, D=0x0C0, E=0x100, H=0x140 (from SVD)
fn pcr_addr(port: Port, pin: u8) -> *mut u32 {
    let port_offset: u32 = match port {
        Port::A => 0x000,
        Port::B => 0x040,
        Port::C => 0x080,
        Port::D => 0x0C0,
        Port::E => 0x100,
        Port::H => 0x140,
    };
    (PORT_BASE + port_offset + (pin as u32) * 4) as *mut u32
}

/// PFSR (Pin Function Select Register) for alternate functions.
/// Offset from PCR: +0x200 (from SVD PORT register layout)
fn pfsr_addr(port: Port, pin: u8) -> *mut u16 {
    let port_offset: u32 = match port {
        Port::A => 0x000,
        Port::B => 0x040,
        Port::C => 0x080,
        Port::D => 0x0C0,
        Port::E => 0x100,
        Port::H => 0x140,
    };
    (PORT_BASE + 0x200 + port_offset + (pin as u32) * 4) as *mut u16
}

/// PODRx (Port Output Data Register) base address + port offset.
/// From SVD: PODRA at PORT_BASE + 0x500, stride = 0x10 per port
fn podr_addr(port: Port) -> *mut u16 {
    let offset: u32 = match port {
        Port::A => 0x500,
        Port::B => 0x510,
        Port::C => 0x520,
        Port::D => 0x530,
        Port::E => 0x540,
        Port::H => 0x550,
    };
    (PORT_BASE + offset) as *mut u16
}

/// PIDRx (Port Input Data Register)
fn pidr_addr(port: Port) -> *const u16 {
    let offset: u32 = match port {
        Port::A => 0x508,
        Port::B => 0x518,
        Port::C => 0x528,
        Port::D => 0x538,
        Port::E => 0x548,
        Port::H => 0x558,
    };
    (PORT_BASE + offset) as *const u16
}

/// Configure a pin's mode, pull, output type, and alternate function.
/// All PORT register writes must be wrapped in gpio_unlock/gpio_lock.
pub fn configure_pin(port: Port, pin: u8, mode: Mode, pull: Pull, otype: OutputType, af: u8) {
    let pcr = pcr_addr(port, pin);
    let pfsr = pfsr_addr(port, pin);

    gpio_unlock();
    unsafe {
        let mut val = core::ptr::read_volatile(pcr);
        // POUTE (output enable): bit 0
        val = (val & !0x01) | if matches!(mode, Mode::Output | Mode::AltFunction) { 1 } else { 0 };
        // NOD (open drain): bit 4
        val = (val & !(1 << 4)) | if matches!(otype, OutputType::OpenDrain) { 1 << 4 } else { 0 };
        // PUU (pull-up): bit 9
        val = (val & !(1 << 9)) | if matches!(pull, Pull::Up) { 1 << 9 } else { 0 };
        // PIN (input always on): bit 8 — enable for input mode
        val |= 1 << 8;
        core::ptr::write_volatile(pcr, val);

        // Set alternate function in PFSR (FSEL field, bits [5:0])
        let pfsr_val = (af as u16) & 0x3F;
        core::ptr::write_volatile(pfsr, pfsr_val);
    }
    gpio_lock();
}

/// Flexible GPIO pin driver (can be input, output, or alt-function).
pub struct Flex<'d, T: GpioPin> {
    pin: Peri<'d, T>,
}

impl<'d, T: GpioPin> Flex<'d, T> {
    pub fn new(pin: Peri<'d, T>) -> Self {
        Self { pin }
    }

    pub fn set_as_input(&mut self, pull: Pull) {
        configure_pin(self.pin.port(), self.pin.pin(), Mode::Input, pull, OutputType::PushPull, 0);
    }

    pub fn set_as_output(&mut self, otype: OutputType) {
        configure_pin(self.pin.port(), self.pin.pin(), Mode::Output, Pull::None, otype, 0);
    }

    pub fn set_as_af(&mut self, af: u8, otype: OutputType) {
        configure_pin(self.pin.port(), self.pin.pin(), Mode::AltFunction, Pull::None, otype, af);
    }

    pub fn is_high(&self) -> bool {
        let pidr = pidr_addr(self.pin.port());
        unsafe { core::ptr::read_volatile(pidr) & (1 << self.pin.pin()) != 0 }
    }

    pub fn is_low(&self) -> bool {
        !self.is_high()
    }

    pub fn set_high(&mut self) {
        let podr = podr_addr(self.pin.port());
        gpio_unlock();
        unsafe {
            let val = core::ptr::read_volatile(podr);
            core::ptr::write_volatile(podr, val | (1 << self.pin.pin()));
        }
        gpio_lock();
    }

    pub fn set_low(&mut self) {
        let podr = podr_addr(self.pin.port());
        gpio_unlock();
        unsafe {
            let val = core::ptr::read_volatile(podr);
            core::ptr::write_volatile(podr, val & !(1 << self.pin.pin()));
        }
        gpio_lock();
    }
}

/// Input pin driver.
pub struct Input<'d, T: GpioPin> {
    pin: Flex<'d, T>,
}

impl<'d, T: GpioPin> Input<'d, T> {
    pub fn new(pin: Peri<'d, T>, pull: Pull) -> Self {
        let mut flex = Flex::new(pin);
        flex.set_as_input(pull);
        Self { pin: flex }
    }

    pub fn is_high(&self) -> bool { self.pin.is_high() }
    pub fn is_low(&self) -> bool { self.pin.is_low() }
}

/// Output pin driver.
pub struct Output<'d, T: GpioPin> {
    pin: Flex<'d, T>,
}

impl<'d, T: GpioPin> Output<'d, T> {
    pub fn new(pin: Peri<'d, T>, initial_level: Level) -> Self {
        let mut flex = Flex::new(pin);
        match initial_level {
            Level::Low => flex.set_low(),
            Level::High => flex.set_high(),
        }
        flex.set_as_output(OutputType::PushPull);
        Self { pin: flex }
    }

    pub fn set_high(&mut self) { self.pin.set_high(); }
    pub fn set_low(&mut self) { self.pin.set_low(); }
    pub fn is_set_high(&self) -> bool { self.pin.is_high() }
    pub fn toggle(&mut self) {
        if self.is_set_high() { self.set_low() } else { self.set_high() }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Level {
    Low,
    High,
}

// embedded-hal 1.0 trait implementations
impl<T: GpioPin> embedded_hal::digital::ErrorType for Output<'_, T> {
    type Error = Infallible;
}

impl<T: GpioPin> embedded_hal::digital::OutputPin for Output<'_, T> {
    fn set_low(&mut self) -> Result<(), Self::Error> { self.set_low(); Ok(()) }
    fn set_high(&mut self) -> Result<(), Self::Error> { self.set_high(); Ok(()) }
}

impl<T: GpioPin> embedded_hal::digital::StatefulOutputPin for Output<'_, T> {
    fn is_set_high(&mut self) -> Result<bool, Self::Error> { Ok(self.is_set_high()) }
    fn is_set_low(&mut self) -> Result<bool, Self::Error> { Ok(!self.is_set_high()) }
}

impl<T: GpioPin> embedded_hal::digital::ErrorType for Input<'_, T> {
    type Error = Infallible;
}

impl<T: GpioPin> embedded_hal::digital::InputPin for Input<'_, T> {
    fn is_high(&mut self) -> Result<bool, Self::Error> { Ok(self.is_high()) }
    fn is_low(&mut self) -> Result<bool, Self::Error> { Ok(self.is_low()) }
}
```

**PCR/PFSR/PODR/PIDR address offsets must be verified against the SVD-generated PAC.** The offsets above are derived from the SVD's PORT peripheral definition (base `0x40053800`). Grep the generated PAC for `PCRA0`, `PODRA`, `PIDRA`, `PFSRA0` register offsets and correct if needed.

- [x] **Step 2: Build check**

```bash
cd embassy/embassy-hdsc
cargo check --target thumbv7em-none-eabi 2>&1 | head -30
```

Expected: compiles (or only linker errors about `memory.x`, which is normal for `cargo check`).

- [x] **Step 3: Commit**

```bash
cd embassy
git add embassy-hdsc/src/gpio.rs
git commit -m "feat(hdsc): add GPIO driver with Flex/Input/Output, embedded-hal traits"
```

---

### Task 7: USART — Blocking mode

**Files:**
- Create: `embassy/embassy-hdsc/src/usart/mod.rs`
- Modify: `embassy/embassy-hdsc/src/lib.rs` — add `pub mod usart;`

Reference: `hdsc/drivers/serial/uart_hc32.c`, `hdsc/soc/hdsc/hc32/hc32f4xx/ll/hc32f460_usart_ll.h`

- [x] **Step 1: Write `src/usart/mod.rs` (blocking mode)**

Create `embassy/embassy-hdsc/src/usart/mod.rs`:

```rust
use embassy_hal_internal::{Peri, PeripheralType};
use crate::gpio::{GpioPin, OutputType};
use crate::rcc;

// USART register offsets (from SVD USART1 at 0x4001D000)
const SR_OFFSET: u32 = 0x00;
const DR_OFFSET: u32 = 0x04;
const BRR_OFFSET: u32 = 0x08;
const CR1_OFFSET: u32 = 0x0C;
const CR2_OFFSET: u32 = 0x10;
const CR3_OFFSET: u32 = 0x14;
const PR_OFFSET: u32 = 0x18;

// CR1 bits
const CR1_TE: u32 = 1 << 3;
const CR1_RE: u32 = 1 << 2;
const CR1_OVER8: u32 = 1 << 15;
const CR1_ML: u32 = 1 << 28; // Mute/UART function enable

// CR2 bits
const CR2_STOP_MASK: u32 = 0x3 << 13;

// SR bits
const SR_TXE: u32 = 1 << 1;  // TX empty
const SR_RXNE: u32 = 1 << 5; // RX not empty
const SR_TC: u32 = 1 << 6;   // TX complete
const SR_ORE: u32 = 1 << 0;  // Overrun error
const SR_FE: u32 = 1 << 3;   // Frame error
const SR_PE: u32 = 1 << 2;   // Parity error

// FCG register and bit for each USART
const USART1_FCG: u32 = 0x4004_8004; // FCG1
const USART1_FCG_BIT: u32 = 1 << 24;
const USART2_FCG: u32 = 0x4004_8004;
const USART2_FCG_BIT: u32 = 1 << 25;
const USART3_FCG: u32 = 0x4004_8004;
const USART3_FCG_BIT: u32 = 1 << 26;
const USART4_FCG: u32 = 0x4004_8004;
const USART4_FCG_BIT: u32 = 1 << 27;

pub(crate) trait SealedInstance {
    fn base_addr() -> u32;
    fn fcg_reg() -> u32;
    fn fcg_bit() -> u32;
}

pub trait Instance: SealedInstance + PeripheralType {}

macro_rules! impl_usart {
    ($name:ident, $base:expr, $fcg:expr, $fcg_bit:expr) => {
        impl SealedInstance for crate::chips::hc32f460::peripherals::$name {
            fn base_addr() -> u32 { $base }
            fn fcg_reg() -> u32 { $fcg }
            fn fcg_bit() -> u32 { $fcg_bit }
        }
        impl Instance for crate::chips::hc32f460::peripherals::$name {}
    };
}

impl_usart!(USART1, 0x4001_D000, USART1_FCG, USART1_FCG_BIT);
impl_usart!(USART2, 0x4002_1000, USART2_FCG, USART2_FCG_BIT);
impl_usart!(USART3, 0x4002_1400, USART3_FCG, USART3_FCG_BIT);
impl_usart!(USART4, 0x4002_1800, USART4_FCG, USART4_FCG_BIT);

#[derive(Clone, Copy, Debug)]
pub enum Parity {
    None,
    Even,
    Odd,
}

#[derive(Clone, Copy, Debug)]
pub enum StopBits {
    One,
    Two,
}

#[derive(Clone, Debug)]
pub struct Config {
    pub baudrate: u32,
    pub parity: Parity,
    pub stop_bits: StopBits,
}

impl Default for Config {
    fn default() -> Self {
        Self { baudrate: 115200, parity: Parity::None, stop_bits: StopBits::One }
    }
}

pub struct Uart<'d, T: Instance> {
    _phantom: core::marker::PhantomData<Peri<'d, T>>,
}

impl<'d, T: Instance> Uart<'d, T> {
    /// Create a new UART in blocking mode.
    /// `tx_pin` and `rx_pin` must be configured for the correct alt-function before calling,
    /// or pass them here and this constructor will configure them.
    pub fn new(
        _usart: Peri<'d, T>,
        tx_pin: Peri<'d, impl GpioPin>,
        rx_pin: Peri<'d, impl GpioPin>,
        tx_af: u8,
        rx_af: u8,
        config: Config,
    ) -> Self {
        // Enable peripheral clock
        rcc::enable_peripheral(T::fcg_reg(), T::fcg_bit());

        // Configure pins
        crate::gpio::configure_pin(tx_pin.port(), tx_pin.pin(), crate::gpio::Mode::AltFunction, crate::gpio::Pull::None, OutputType::PushPull, tx_af);
        crate::gpio::configure_pin(rx_pin.port(), rx_pin.pin(), crate::gpio::Mode::Input, crate::gpio::Pull::Up, OutputType::PushPull, rx_af);

        let base = T::base_addr();
        unsafe {
            // Reset CR registers
            core::ptr::write_volatile((base + CR1_OFFSET) as *mut u32, 0);
            core::ptr::write_volatile((base + CR2_OFFSET) as *mut u32, 0);
            core::ptr::write_volatile((base + CR3_OFFSET) as *mut u32, 0);

            // Set baud rate
            Self::set_baudrate(base, config.baudrate);

            // Configure CR1: enable TX + RX
            let mut cr1 = CR1_TE | CR1_RE;
            // Parity
            match config.parity {
                Parity::None => {},
                Parity::Even => cr1 |= (1 << 10) | (1 << 9), // PCE + PS=even
                Parity::Odd => cr1 |= (1 << 10) | (1 << 9) | (1 << 4), // PCE + PS=odd
            }
            core::ptr::write_volatile((base + CR1_OFFSET) as *mut u32, cr1);

            // Configure CR2: stop bits
            let cr2 = match config.stop_bits {
                StopBits::One => 0,
                StopBits::Two => 1 << 13,
            };
            core::ptr::write_volatile((base + CR2_OFFSET) as *mut u32, cr2);
        }

        Self { _phantom: core::marker::PhantomData }
    }

    unsafe fn set_baudrate(base: u32, baudrate: u32) {
        let pclk = rcc::pclk1_freq();
        // Oversample x16 mode (OVER8=0)
        // div_i = pclk / (baudrate * 16)
        let div_i = pclk / (baudrate * 16);
        let div_f = 127u32; // Fractional divider — simplified (matches Zephyr FIXME)

        let brr = ((div_i - 1) << 8) | (div_f & 0x7F);
        core::ptr::write_volatile((base + BRR_OFFSET) as *mut u32, brr);
        core::ptr::write_volatile((base + PR_OFFSET) as *mut u32, 0); // prescaler = 1
    }

    /// Blocking write a single byte.
    pub fn blocking_write_byte(&self, byte: u8) {
        let base = T::base_addr();
        unsafe {
            // Wait for TXE
            while core::ptr::read_volatile((base + SR_OFFSET) as *const u32) & SR_TXE == 0 {}
            core::ptr::write_volatile((base + DR_OFFSET) as *mut u32, byte as u32);
        }
    }

    /// Blocking read a single byte.
    pub fn blocking_read_byte(&self) -> u8 {
        let base = T::base_addr();
        unsafe {
            // Wait for RXNE
            while core::ptr::read_volatile((base + SR_OFFSET) as *const u32) & SR_RXNE == 0 {}
            core::ptr::read_volatile((base + DR_OFFSET) as *const u32) as u8
        }
    }

    /// Blocking write a buffer.
    pub fn blocking_write(&self, buf: &[u8]) {
        for &byte in buf {
            self.blocking_write_byte(byte);
        }
        // Wait for TC (transmit complete)
        let base = T::base_addr();
        unsafe {
            while core::ptr::read_volatile((base + SR_OFFSET) as *const u32) & SR_TC == 0 {}
        }
    }

    /// Blocking read into a buffer.
    pub fn blocking_read(&self, buf: &mut [u8]) {
        for byte in buf.iter_mut() {
            *byte = self.blocking_read_byte();
        }
    }
}

// embedded-io blocking traits
impl<T: Instance> embedded_io::ErrorType for Uart<'_, T> {
    type Error = embedded_io::ErrorKind;
}

impl<T: Instance> embedded_io::Write for Uart<'_, T> {
    fn write(&mut self, buf: &[u8]) -> Result<usize, Self::Error> {
        self.blocking_write(buf);
        Ok(buf.len())
    }

    fn flush(&mut self) -> Result<(), Self::Error> {
        let base = T::base_addr();
        unsafe {
            while core::ptr::read_volatile((base + SR_OFFSET) as *const u32) & SR_TC == 0 {}
        }
        Ok(())
    }
}

impl<T: Instance> embedded_io::Read for Uart<'_, T> {
    fn read(&mut self, buf: &mut [u8]) -> Result<usize, Self::Error> {
        if buf.is_empty() { return Ok(0); }
        buf[0] = self.blocking_read_byte();
        Ok(1)
    }
}
```

**Verify USART base addresses against SVD**: USART1=`0x4001D000` (confirmed), USART2/3/4 addresses from DTS and SVD.

**Verify SR/DR/BRR/CR1 register offsets** against the PAC's generated USART module. The offsets above are from the SVD (`USART1` has size `0x1C` = 7 registers * 4 bytes each: SR, DR, BRR, CR1, CR2, CR3, PR at offsets 0x00–0x18).

**Verify CR1/CR2 bit positions** against the LL header (`hc32f460_usart_ll.h`) and PAC.

- [x] **Step 2: Add module to `lib.rs`**

In `embassy/embassy-hdsc/src/lib.rs`, add:

```rust
#[cfg(usart)]
pub mod usart;
```

- [x] **Step 3: Build check**

```bash
cd embassy/embassy-hdsc
cargo check --target thumbv7em-none-eabi
```

Expected: compiles cleanly (all modules now exist).

- [x] **Step 4: Commit**

```bash
cd embassy
git add embassy-hdsc/src/usart/ embassy-hdsc/src/lib.rs
git commit -m "feat(hdsc): add blocking USART driver with embedded-io traits"
```

---

### Task 8: Example project — blinky + UART hello

**Files:**
- Create: `embassy/examples/hc32f460/Cargo.toml`
- Create: `embassy/examples/hc32f460/.cargo/config.toml`
- Create: `embassy/examples/hc32f460/src/bin/blinky.rs`
- Create: `embassy/examples/hc32f460/src/bin/uart_hello.rs`

- [x] **Step 1: Create example project structure**

```bash
mkdir -p embassy/examples/hc32f460/src/bin
mkdir -p embassy/examples/hc32f460/.cargo
```

- [x] **Step 2: Write `Cargo.toml`**

Create `embassy/examples/hc32f460/Cargo.toml`:

```toml
[package]
name = "hc32f460-examples"
version = "0.1.0"
edition = "2021"

[dependencies]
embassy-hdsc = { path = "../../embassy-hdsc", features = ["hc32f460", "defmt", "time-driver-timera1"] }
embassy-executor = { path = "../../embassy-executor", features = ["defmt", "arch-cortex-m", "executor-thread"] }
embassy-time = { path = "../../embassy-time", features = ["defmt"] }
cortex-m = { version = "0.7", features = ["critical-section-single-core", "inline-asm"] }
cortex-m-rt = "0.7"
defmt = "1.0"
defmt-rtt = "1.0"
panic-probe = { version = "1.0", features = ["print-defmt"] }

[[bin]]
name = "blinky"
path = "src/bin/blinky.rs"

[[bin]]
name = "uart_hello"
path = "src/bin/uart_hello.rs"
```

- [x] **Step 3: Write `.cargo/config.toml`**

Create `embassy/examples/hc32f460/.cargo/config.toml`:

```toml
[target.'cfg(all(target_arch = "arm", target_os = "none"))']
runner = "probe-rs run --chip HC32F460"

[build]
target = "thumbv7em-none-eabi"

[env]
DEFMT_LOG = "trace"
```

- [x] **Step 4: Write `blinky.rs`**

Create `embassy/examples/hc32f460/src/bin/blinky.rs`:

```rust
#![no_std]
#![no_main]

use defmt::info;
use embassy_executor::Spawner;
use embassy_hdsc::gpio::{Level, Output};
use embassy_hdsc::Config;
use {defmt_rtt as _, panic_probe as _};

#[embassy_executor::main]
async fn main(_spawner: Spawner) {
    let p = embassy_hdsc::init(Config::default());

    info!("Blinky starting!");

    // LED on PE6 (HC32F460 C1 board — adjust pin for your board)
    let mut led = Output::new(p.PE6.into(), Level::Low);

    loop {
        info!("LED on");
        led.set_high();
        embassy_time::Timer::after_millis(500).await;

        info!("LED off");
        led.set_low();
        embassy_time::Timer::after_millis(500).await;
    }
}
```

- [x] **Step 5: Write `uart_hello.rs`**

Create `embassy/examples/hc32f460/src/bin/uart_hello.rs`:

```rust
#![no_std]
#![no_main]

use defmt::info;
use embassy_executor::Spawner;
use embassy_hdsc::usart::{Config as UartConfig, Uart};
use embassy_hdsc::Config;
use embedded_io::Write;
use {defmt_rtt as _, panic_probe as _};

#[embassy_executor::main]
async fn main(_spawner: Spawner) {
    let p = embassy_hdsc::init(Config::default());

    info!("UART hello starting!");

    // USART1: TX=PA9 (AF5), RX=PA10 (AF5) — verify AF number from datasheet/DTS pinctrl
    let mut uart = Uart::new(
        p.USART1.into(),
        p.PA9.into(),
        p.PA10.into(),
        5, // TX alternate function
        5, // RX alternate function
        UartConfig::default(),
    );

    loop {
        let _ = uart.write(b"Hello from embassy-hdsc!\r\n");
        embassy_time::Timer::after_secs(1).await;
    }
}
```

- [x] **Step 6: Build examples**

```bash
cd embassy/examples/hc32f460
cargo build --bin blinky
cargo build --bin uart_hello
```

Expected: both compile. If time driver is not yet implemented, the blinky example will fail to link (missing `_embassy_time_now`). That's addressed in Phase 2 Task 10.

For a Phase 1 blinky without async, create a simpler version using `cortex_m::asm::delay()` instead of `embassy_time::Timer`.

- [x] **Step 7: Commit**

```bash
cd embassy
git add examples/hc32f460/
git commit -m "feat(examples): add hc32f460 blinky and uart_hello examples"
```

---

## Phase 2 — Async Core

### Task 9: Expand `init()` with full boot sequence

**Files:**
- Modify: `embassy/embassy-hdsc/src/chips/hc32f460.rs`

Reference: `hdsc/soc/hdsc/hc32/hc32f4xx/soc.c` — `hdsc_hc32f4_init` + `PORT_DebugPortSetting`

- [x] **Step 1: Expand `init()` in `chips/hc32f460.rs`**

Replace the `init` function with the full boot sequence:

```rust
pub fn init(config: crate::Config) -> Peripherals {
    let p = Peripherals::take();

    // 1. SRAM and flash init (already done in rcc::init, but ensure order)
    crate::rcc::init(config.rcc);

    // 2. Release debug port pins (JTDO, TRST, JTDI) for GPIO use
    // Unlock GPIO, clear PSPCR bits for unused JTAG pins, lock
    unsafe {
        crate::gpio::gpio_unlock_raw();
        let pspcr = 0x4005_3C04 as *mut u32; // PSPCR register — verify from SVD
        let val = core::ptr::read_volatile(pspcr);
        core::ptr::write_volatile(pspcr, val & !0x1F); // Clear JTAG pin assignment
        crate::gpio::gpio_lock_raw();
    }

    // 3. Clear INTC SEL registers
    crate::intc::clear_all();

    // 4. Init time driver (if feature enabled)
    #[cfg(feature = "time-driver-timera1")]
    crate::time_driver::init();

    // 5. Enable interrupts
    unsafe { cortex_m::interrupt::enable() };

    p
}
```

Add public unlock/lock helpers to `gpio.rs`:

```rust
/// Raw GPIO unlock (for use in init). Public within crate.
pub(crate) fn gpio_unlock_raw() { gpio_unlock(); }
pub(crate) fn gpio_lock_raw() { gpio_lock(); }
```

- [x] **Step 2: Build check**

```bash
cd embassy/embassy-hdsc
cargo check --target thumbv7em-none-eabi
```

- [x] **Step 3: Commit**

```bash
cd embassy
git add embassy-hdsc/src/chips/hc32f460.rs embassy-hdsc/src/gpio.rs
git commit -m "feat(hdsc): expand init() with full boot sequence, debug port release, INTC clear"
```

---

### Task 10: Time driver — TimerA

**Files:**
- Create: `embassy/embassy-hdsc/src/time_driver.rs`
- Modify: `embassy/embassy-hdsc/src/lib.rs` — add module

Reference: `embassy-mcxa/src/ostimer.rs`, `embassy-time-driver/src/lib.rs`

The time driver uses TimerA1 (16-bit timer) with overflow counting to provide a 64-bit 1 MHz tick counter.

- [x] **Step 1: Write `src/time_driver.rs`**

Create `embassy/embassy-hdsc/src/time_driver.rs`:

```rust
use core::cell::RefCell;
use core::sync::atomic::{AtomicU32, Ordering};
use core::task::Waker;

use critical_section::Mutex;
use embassy_sync::blocking_mutex::raw::CriticalSectionRawMutex;
use embassy_time_driver::Driver;
use embassy_time_queue_utils::Queue;

use crate::intc;
use crate::interrupt;
use crate::pac::interrupt_source::source;
use crate::rcc;

// TimerA1 registers (from SVD: TMRA1 at base address — verify)
const TMRA1_BASE: u32 = 0x4002_0000; // Verify from SVD
const CNTER: u32 = TMRA1_BASE + 0x00; // Counter register
const PERAR: u32 = TMRA1_BASE + 0x04; // Period register
const BCSTR: u32 = TMRA1_BASE + 0x08; // Base control/status
const ICONR: u32 = TMRA1_BASE + 0x0C; // Interrupt control
const STFLR: u32 = TMRA1_BASE + 0x10; // Status flags

// BCSTR bits
const BCSTR_START: u32 = 1 << 0;
const BCSTR_OVSTP: u32 = 1 << 3; // Overflow stop (0 = continue)
const BCSTR_ITENOVF: u32 = 1 << 12; // Overflow interrupt enable

// FCG2 bit for TimerA1
const TMRA1_FCG: u32 = 0x4004_8008; // FCG2
const TMRA1_FCG_BIT: u32 = 1 << 20; // Verify from DTS clocks property

// NVIC IRQ line assigned to TimerA1 overflow
const TMRA1_OVF_IRQ: u16 = 10; // Assign a dedicated IRQ line (0-127) for the time driver

struct AlarmState {
    timestamp: u64,
    waker: Option<Waker>,
}

impl AlarmState {
    const fn new() -> Self {
        Self { timestamp: u64::MAX, waker: None }
    }
}

struct TimeDriver {
    overflow_count: AtomicU32,
    queue: Mutex<RefCell<Queue>>,
}

embassy_time_driver::time_driver_impl!(static DRIVER: TimeDriver = TimeDriver {
    overflow_count: AtomicU32::new(0),
    queue: Mutex::new(RefCell::new(Queue::new())),
});

impl TimeDriver {
    fn on_interrupt(&self) {
        // Clear overflow flag
        unsafe {
            let stflr = core::ptr::read_volatile(STFLR as *const u32);
            core::ptr::write_volatile(STFLR as *mut u32, stflr & !(1 << 0)); // Clear OVF flag
        }

        self.overflow_count.fetch_add(1, Ordering::Relaxed);
        self.trigger_alarm();
    }

    fn trigger_alarm(&self) {
        let now = self.now();
        critical_section::with(|cs| {
            let mut queue = self.queue.borrow(cs).borrow_mut();
            queue.next_expiration(now);
        });
    }
}

impl Driver for TimeDriver {
    fn now(&self) -> u64 {
        // Read 16-bit counter + overflow count to form 64-bit tick
        // Must handle race: overflow can happen between reading counter and overflow_count
        loop {
            let ovf1 = self.overflow_count.load(Ordering::Relaxed);
            let cnt = unsafe { core::ptr::read_volatile(CNTER as *const u16) } as u64;
            let ovf2 = self.overflow_count.load(Ordering::Relaxed);
            if ovf1 == ovf2 {
                return (ovf1 as u64) * (u16::MAX as u64 + 1) + cnt;
            }
        }
    }

    fn schedule_wake(&self, at: u64, waker: &Waker) {
        critical_section::with(|cs| {
            let mut queue = self.queue.borrow(cs).borrow_mut();
            queue.schedule_wake(at, waker);
        });
    }
}

/// Initialize the time driver. Called from `chips::hc32f460::init()`.
pub(crate) fn init() {
    // Enable TimerA1 clock
    rcc::enable_peripheral(TMRA1_FCG, TMRA1_FCG_BIT);

    unsafe {
        // Stop timer
        let bcstr = core::ptr::read_volatile(BCSTR as *const u32);
        core::ptr::write_volatile(BCSTR as *mut u32, bcstr & !BCSTR_START);

        // Set period to max (0xFFFF for 16-bit timer)
        core::ptr::write_volatile(PERAR as *mut u16, 0xFFFF);

        // Reset counter
        core::ptr::write_volatile(CNTER as *mut u16, 0);

        // Configure prescaler for 1 MHz tick
        // TimerA clock source is PCLK0. If PCLK0 = 200 MHz, prescaler = 200.
        // BCSTR CKDIV field: check available prescaler values.
        // TimerA prescalers: 1, 2, 4, 8, 16, 32, 64, 128, 256, 512, 1024
        // 200 MHz / 256 = 781.25 kHz (closest below 1 MHz)
        // Alternative: use PCLK1 = 100 MHz, prescaler = 128 → 781 kHz
        // Or: adjust PCLK0 prescaler so that PCLK0/N = 1 MHz exactly.
        //
        // For exact 1 MHz: if HSE=8MHz, MPLL N=50, P=2 → 200 MHz sysclk
        // PCLK0 = 200 MHz (Div1 in default config)
        // Need prescaler = 200 — not a power of 2, not available in TimerA CKDIV.
        //
        // Solution: Use PCLK1 (100 MHz) as TimerA clock source if supported,
        // or reconsider prescaler. TimerA may support HW clock select.
        //
        // Fallback: use prescaler 128 → 100MHz/128 ≈ 781.25 kHz, then adjust
        // tick math. But embassy-time expects exact tick-hz matching.
        //
        // Better solution: change PCLK0 to give exact division, or use Timer6
        // (32-bit) if available. For now, use the closest prescaler and document
        // the tick inaccuracy, or adjust the embassy-time-driver tick-hz feature.
        //
        // IMPLEMENTATION NOTE: The prescaler value and tick frequency MUST be
        // validated against the actual timer clock input. The values here assume
        // PCLK0 = 200 MHz. Adjust the CKDIV field in BCSTR accordingly.
        // CKDIV is bits [7:4] of BCSTR. Values: 0=1, 1=2, 2=4, ... 10=1024.
        let ckdiv = 7u32; // /128 → 200MHz/128 = 1.5625 MHz (example — adjust!)
        let bcstr = (core::ptr::read_volatile(BCSTR as *const u32) & !0xF0) | (ckdiv << 4);
        core::ptr::write_volatile(BCSTR as *mut u32, bcstr);

        // Enable overflow interrupt
        let bcstr = core::ptr::read_volatile(BCSTR as *const u32);
        core::ptr::write_volatile(BCSTR as *mut u32, bcstr | BCSTR_ITENOVF);

        // Map TimerA1 overflow interrupt to NVIC line
        intc::irq_register(TMRA1_OVF_IRQ, source::TMRA1_OVF);

        // Set IRQ priority and enable
        cortex_m::peripheral::NVIC::unmask(crate::pac::Interrupt::INT010);

        // Start timer
        let bcstr = core::ptr::read_volatile(BCSTR as *const u32);
        core::ptr::write_volatile(BCSTR as *mut u32, bcstr | BCSTR_START);
    }
}

/// TimerA1 overflow interrupt handler — must be bound to the NVIC line assigned above.
#[no_mangle]
unsafe extern "C" fn Int010_Handler() {
    DRIVER.on_interrupt();
}
```

**Critical notes:**
- The prescaler/tick-hz relationship needs exact calculation. If an exact 1 MHz tick is not achievable with TimerA's available prescalers, either (a) adjust the `tick-hz` feature to match the actual timer frequency, or (b) use a different timer (Timer6 is 32-bit with more flexible prescalers).
- The NVIC IRQ number (10) is arbitrary — it just needs to be consistent between the SEL register write and the handler function name.
- Verify TMRA1 register base address from SVD (search for `TMRA1`).

- [x] **Step 2: Add module to `lib.rs`**

In `embassy/embassy-hdsc/src/lib.rs`:

```rust
#[cfg(feature = "_time-driver")]
mod time_driver;
```

- [x] **Step 3: Build check**

```bash
cd embassy/embassy-hdsc
cargo check --target thumbv7em-none-eabi --features time-driver-timera1
```

- [x] **Step 4: Commit**

```bash
cd embassy
git add embassy-hdsc/src/time_driver.rs embassy-hdsc/src/lib.rs
git commit -m "feat(hdsc): add TimerA-based time driver for embassy-time (1 MHz tick)"
```

---

### Task 11: DMA module

**Files:**
- Create: `embassy/embassy-hdsc/src/dma.rs`
- Modify: `embassy/embassy-hdsc/src/lib.rs` — add `pub mod dma;`

Reference: `hdsc/drivers/dma/dma_hc32.c`, `hdsc/soc/hdsc/hc32/hc32f4xx/ll/hc32f460_dmac_ll.h`, `embassy-mcxa/src/dma.rs`

- [x] **Step 1: Write `src/dma.rs`**

Create `embassy/embassy-hdsc/src/dma.rs`:

```rust
use core::future::poll_fn;
use core::sync::atomic::{AtomicBool, Ordering};
use core::task::Poll;

use embassy_hal_internal::{Peri, PeripheralType};
use embassy_sync::waitcell::WaitCell;

use crate::intc;
use crate::pac::interrupt_source::source;
use crate::rcc;

// DMA controller base addresses (from SVD)
const DMA1_BASE: u32 = 0x4005_3000;
const DMA2_BASE: u32 = 0x4005_3400;

// DMA register offsets
const EN: u32 = 0x00;        // DMA enable
const INTSTAT0: u32 = 0x04;  // Transfer complete status
const INTSTAT1: u32 = 0x08;  // Block transfer complete status
const INTCLR0: u32 = 0x0C;   // TC clear
const INTCLR1: u32 = 0x10;   // BTC clear
const CHEN: u32 = 0x14;      // Channel enable

// Per-channel register offsets (channel n at base + 0x40 + n*0x40)
const CH_OFFSET: u32 = 0x40;
const SAR: u32 = 0x00;   // Source address
const DAR: u32 = 0x04;   // Destination address
const DTCTL: u32 = 0x08; // Data transfer control (block size, transfer count)
const RPT: u32 = 0x0C;   // Repeat
const SNSEQCTL: u32 = 0x10;
const DNSEQCTL: u32 = 0x14;
const LLP: u32 = 0x18;   // Linked list pointer
const CHCTL: u32 = 0x1C; // Channel control

// AOS trigger source registers
const AOS_DMA1_TRIG_BASE: u32 = 0x4001_0814;
const AOS_DMA2_TRIG_BASE: u32 = 0x4001_0824;

// FCG0 bits for DMA
const DMA1_FCG_BIT: u32 = 1 << 14;
const DMA2_FCG_BIT: u32 = 1 << 15;
const FCG0: u32 = 0x4004_8000;

const NUM_CHANNELS: usize = 4;
const TOTAL_CHANNELS: usize = 8; // 4 per controller, 2 controllers

static CHANNEL_WAKERS: [WaitCell; TOTAL_CHANNELS] = [const { WaitCell::new() }; TOTAL_CHANNELS];
static CHANNEL_COMPLETE: [AtomicBool; TOTAL_CHANNELS] = [const { AtomicBool::new(false) }; TOTAL_CHANNELS];

pub(crate) trait SealedChannel {
    fn controller_base() -> u32;
    fn channel_index() -> usize; // 0-3 within controller
    fn global_index() -> usize;  // 0-7 across both controllers
    fn tc_source() -> u32;       // INTC source ID for transfer complete
}

pub trait Channel: SealedChannel + PeripheralType {}

macro_rules! impl_dma_channel {
    ($name:ident, $base:expr, $ch:expr, $global:expr, $tc_src:expr) => {
        impl SealedChannel for crate::chips::hc32f460::peripherals::$name {
            fn controller_base() -> u32 { $base }
            fn channel_index() -> usize { $ch }
            fn global_index() -> usize { $global }
            fn tc_source() -> u32 { $tc_src }
        }
        impl Channel for crate::chips::hc32f460::peripherals::$name {}
    };
}

impl_dma_channel!(DMA1_CH0, DMA1_BASE, 0, 0, source::DMA1_TC0);
impl_dma_channel!(DMA1_CH1, DMA1_BASE, 1, 1, source::DMA1_TC1);
impl_dma_channel!(DMA1_CH2, DMA1_BASE, 2, 2, source::DMA1_TC2);
impl_dma_channel!(DMA1_CH3, DMA1_BASE, 3, 3, source::DMA1_TC3);
impl_dma_channel!(DMA2_CH0, DMA2_BASE, 0, 4, source::DMA2_TC0);
impl_dma_channel!(DMA2_CH1, DMA2_BASE, 1, 5, source::DMA2_TC1);
impl_dma_channel!(DMA2_CH2, DMA2_BASE, 2, 6, source::DMA2_TC2);
impl_dma_channel!(DMA2_CH3, DMA2_BASE, 3, 7, source::DMA2_TC3);

/// Initialize DMA controllers. Called from `chips::hc32f460::init()`.
pub(crate) fn init() {
    // Enable DMA1 and DMA2 clocks (FCG0)
    rcc::enable_peripheral(FCG0, DMA1_FCG_BIT | DMA2_FCG_BIT);

    unsafe {
        // Enable DMA controllers
        core::ptr::write_volatile((DMA1_BASE + EN) as *mut u32, 1);
        core::ptr::write_volatile((DMA2_BASE + EN) as *mut u32, 1);
    }
}

/// Set the AOS trigger source for a DMA channel.
pub fn set_trigger_source<C: Channel>(trigger_source: u32) {
    let aos_base = if C::controller_base() == DMA1_BASE {
        AOS_DMA1_TRIG_BASE
    } else {
        AOS_DMA2_TRIG_BASE
    };
    let addr = aos_base + (C::channel_index() as u32) * 4;
    unsafe {
        core::ptr::write_volatile(addr as *mut u32, trigger_source);
    }
}

/// Configure and start a DMA transfer (memory-to-peripheral or peripheral-to-memory).
pub struct Transfer<'d, C: Channel> {
    _channel: Peri<'d, C>,
}

impl<'d, C: Channel> Transfer<'d, C> {
    /// Start a new DMA transfer.
    /// `src` = source address, `dst` = destination address
    /// `count` = number of transfers, `width` = 0 (byte), 1 (half-word), 2 (word)
    /// `src_inc` = source address increment, `dst_inc` = dest address increment
    pub fn new(
        channel: Peri<'d, C>,
        src: u32,
        dst: u32,
        count: u16,
        width: u8,
        src_inc: bool,
        dst_inc: bool,
        trigger_source: u32,
        irq_line: u16,
    ) -> Self {
        let base = C::controller_base();
        let ch = C::channel_index();
        let ch_base = base + CH_OFFSET + (ch as u32) * CH_OFFSET;

        // Set AOS trigger
        set_trigger_source::<C>(trigger_source);

        unsafe {
            // Disable channel first
            let chen = core::ptr::read_volatile((base + CHEN) as *const u32);
            core::ptr::write_volatile((base + CHEN) as *mut u32, chen & !(1 << ch));

            // Source address
            core::ptr::write_volatile((ch_base + SAR) as *mut u32, src);
            // Destination address
            core::ptr::write_volatile((ch_base + DAR) as *mut u32, dst);
            // Transfer count + block size
            core::ptr::write_volatile((ch_base + DTCTL) as *mut u32, ((count as u32) << 16) | 1);

            // Channel control: width, increment modes
            let mut chctl: u32 = 0;
            chctl |= (width as u32 & 0x3) << 0; // BLKSIZE/SINC etc — verify bit layout
            if src_inc { chctl |= 1 << 6; }
            if dst_inc { chctl |= 1 << 8; }
            chctl |= 1 << 12; // Transfer complete interrupt enable
            core::ptr::write_volatile((ch_base + CHCTL) as *mut u32, chctl);

            // Clear transfer complete flag
            core::ptr::write_volatile((base + INTCLR0) as *mut u32, 1 << ch);

            // Map TC interrupt to NVIC
            CHANNEL_COMPLETE[C::global_index()].store(false, Ordering::Relaxed);
            intc::irq_register(irq_line, C::tc_source());

            // Enable channel
            let chen = core::ptr::read_volatile((base + CHEN) as *const u32);
            core::ptr::write_volatile((base + CHEN) as *mut u32, chen | (1 << ch));
        }

        Self { _channel: channel }
    }

    /// Wait for the transfer to complete.
    pub async fn wait(self) {
        poll_fn(|cx| {
            if CHANNEL_COMPLETE[C::global_index()].load(Ordering::Relaxed) {
                return Poll::Ready(());
            }
            CHANNEL_WAKERS[C::global_index()].register(cx.waker());
            if CHANNEL_COMPLETE[C::global_index()].load(Ordering::Relaxed) {
                return Poll::Ready(());
            }
            Poll::Pending
        })
        .await;
    }
}

/// DMA interrupt handler — call from the NVIC ISR bound to a DMA TC interrupt.
/// `global_ch` is 0-7 (0-3 = DMA1, 4-7 = DMA2).
pub fn on_interrupt(global_ch: usize) {
    let (base, ch) = if global_ch < 4 {
        (DMA1_BASE, global_ch)
    } else {
        (DMA2_BASE, global_ch - 4)
    };

    unsafe {
        // Check and clear TC flag
        let stat = core::ptr::read_volatile((base + INTSTAT0) as *const u32);
        if stat & (1 << ch) != 0 {
            core::ptr::write_volatile((base + INTCLR0) as *mut u32, 1 << ch);
            CHANNEL_COMPLETE[global_ch].store(true, Ordering::Relaxed);
            CHANNEL_WAKERS[global_ch].wake();
        }
    }
}
```

**DMA register bit layouts (CHCTL, DTCTL)** must be verified against the SVD-generated PAC. The bit positions above are representative — the HC32F460 DMA has specific fields for SINC (source increment), DINC (dest increment), HSIZE (transfer width), BLKSIZE, CNT, etc. Cross-reference with `hc32f460_dmac_ll.h` for exact positions.

- [x] **Step 2: Add module and DMA init call**

In `embassy/embassy-hdsc/src/lib.rs`:

```rust
#[cfg(dma)]
pub mod dma;
```

In `embassy/embassy-hdsc/src/chips/hc32f460.rs`, add DMA init to the `init()` function:

```rust
// After rcc::init(config.rcc):
#[cfg(dma)]
crate::dma::init();
```

- [x] **Step 3: Build check**

```bash
cd embassy/embassy-hdsc
cargo check --target thumbv7em-none-eabi
```

- [x] **Step 4: Commit**

```bash
cd embassy
git add embassy-hdsc/src/dma.rs embassy-hdsc/src/lib.rs embassy-hdsc/src/chips/hc32f460.rs
git commit -m "feat(hdsc): add DMA module with 8 channels, AOS trigger mapping, async Transfer"
```

---

### Task 12: USART — Async interrupt-driven mode

**Files:**
- Create: `embassy/embassy-hdsc/src/usart/buffered.rs`
- Modify: `embassy/embassy-hdsc/src/usart/mod.rs`

Reference: `embassy-mcxa/src/lpuart/buffered.rs`

- [x] **Step 1: Write `src/usart/buffered.rs`**

Create `embassy/embassy-hdsc/src/usart/buffered.rs`:

```rust
use core::future::poll_fn;
use core::task::Poll;

use embassy_sync::waitcell::WaitCell;

use super::{Instance, SR_OFFSET, DR_OFFSET, CR1_OFFSET, SR_RXNE, SR_TXE};

static TX_WAKER: WaitCell = WaitCell::new();
static RX_WAKER: WaitCell = WaitCell::new();

const RX_BUF_SIZE: usize = 256;
static mut RX_BUF: [u8; RX_BUF_SIZE] = [0; RX_BUF_SIZE];
static mut RX_HEAD: usize = 0;
static mut RX_TAIL: usize = 0;

const TX_BUF_SIZE: usize = 256;
static mut TX_BUF: [u8; TX_BUF_SIZE] = [0; TX_BUF_SIZE];
static mut TX_HEAD: usize = 0;
static mut TX_TAIL: usize = 0;

/// USART interrupt handler — call from the bound NVIC ISR.
/// Handles RXNE (receive) and TXE (transmit empty) interrupts.
pub fn on_interrupt(base: u32) {
    unsafe {
        let sr = core::ptr::read_volatile((base + SR_OFFSET) as *const u32);

        // RX: byte received
        if sr & SR_RXNE != 0 {
            let byte = core::ptr::read_volatile((base + DR_OFFSET) as *const u32) as u8;
            let next_head = (RX_HEAD + 1) % RX_BUF_SIZE;
            if next_head != RX_TAIL {
                RX_BUF[RX_HEAD] = byte;
                RX_HEAD = next_head;
            }
            RX_WAKER.wake();
        }

        // TX: ready for next byte
        if sr & SR_TXE != 0 {
            if TX_TAIL != TX_HEAD {
                let byte = TX_BUF[TX_TAIL];
                TX_TAIL = (TX_TAIL + 1) % TX_BUF_SIZE;
                core::ptr::write_volatile((base + DR_OFFSET) as *mut u32, byte as u32);
            } else {
                // Disable TXE interrupt when buffer empty
                let cr1 = core::ptr::read_volatile((base + CR1_OFFSET) as *const u32);
                core::ptr::write_volatile((base + CR1_OFFSET) as *mut u32, cr1 & !(1 << 7));
            }
            TX_WAKER.wake();
        }
    }
}

/// Async read a single byte.
pub async fn read_byte(base: u32) -> u8 {
    poll_fn(|cx| {
        unsafe {
            if RX_TAIL != RX_HEAD {
                let byte = RX_BUF[RX_TAIL];
                RX_TAIL = (RX_TAIL + 1) % RX_BUF_SIZE;
                return Poll::Ready(byte);
            }
        }
        RX_WAKER.register(cx.waker());
        unsafe {
            if RX_TAIL != RX_HEAD {
                let byte = RX_BUF[RX_TAIL];
                RX_TAIL = (RX_TAIL + 1) % RX_BUF_SIZE;
                return Poll::Ready(byte);
            }
        }
        Poll::Pending
    })
    .await
}

/// Async write a buffer.
pub async fn write(base: u32, buf: &[u8]) {
    for &byte in buf {
        poll_fn(|cx| {
            unsafe {
                let next_head = (TX_HEAD + 1) % TX_BUF_SIZE;
                if next_head != TX_TAIL {
                    TX_BUF[TX_HEAD] = byte;
                    TX_HEAD = next_head;
                    // Enable TXE interrupt
                    let cr1 = core::ptr::read_volatile((base + CR1_OFFSET) as *const u32);
                    core::ptr::write_volatile((base + CR1_OFFSET) as *mut u32, cr1 | (1 << 7));
                    return Poll::Ready(());
                }
            }
            TX_WAKER.register(cx.waker());
            unsafe {
                let next_head = (TX_HEAD + 1) % TX_BUF_SIZE;
                if next_head != TX_TAIL {
                    TX_BUF[TX_HEAD] = byte;
                    TX_HEAD = next_head;
                    let cr1 = core::ptr::read_volatile((base + CR1_OFFSET) as *const u32);
                    core::ptr::write_volatile((base + CR1_OFFSET) as *mut u32, cr1 | (1 << 7));
                    return Poll::Ready(());
                }
            }
            Poll::Pending
        })
        .await;
    }
}

/// Enable RXNE interrupt for async receive.
pub fn enable_rx_interrupt(base: u32) {
    unsafe {
        let cr1 = core::ptr::read_volatile((base + CR1_OFFSET) as *const u32);
        core::ptr::write_volatile((base + CR1_OFFSET) as *mut u32, cr1 | (1 << 5)); // RXNEIE
    }
}
```

**Known limitation:** This uses global statics for the ring buffers, so only one USART can use async mode at a time. For multi-USART async support, make the buffers per-instance (use an array indexed by USART instance, or use generics). Improve in a follow-up.

- [x] **Step 2: Add buffered module to `usart/mod.rs`**

Add to `embassy/embassy-hdsc/src/usart/mod.rs`:

```rust
pub mod buffered;
```

Also make the SR/CR constants `pub(crate)` so `buffered.rs` can import them.

- [x] **Step 3: Wire interrupt handler**

The USART RXNE and TXE interrupts must be mapped to NVIC lines via INTC SEL and the handler must call `buffered::on_interrupt()`. This wiring happens in the user's `bind_interrupts!` or in the USART constructor when async mode is enabled. Add a helper to `usart/mod.rs`:

```rust
/// Enable async mode for this USART instance.
/// Maps RXNE and TXE interrupts to the given NVIC lines.
pub fn enable_async<T: Instance>(rxne_irq: u16, txe_irq: u16) {
    use crate::intc;
    unsafe {
        intc::irq_register(rxne_irq, T::rxne_source());
        intc::irq_register(txe_irq, T::txe_source());
    }
    buffered::enable_rx_interrupt(T::base_addr());
}
```

Add `rxne_source()` and `txe_source()` methods to `SealedInstance`:

```rust
pub(crate) trait SealedInstance {
    fn base_addr() -> u32;
    fn fcg_reg() -> u32;
    fn fcg_bit() -> u32;
    fn rxne_source() -> u32;
    fn txe_source() -> u32;
}
```

Update `impl_usart!` macro to include source IDs.

- [x] **Step 4: Build check and commit**

```bash
cd embassy/embassy-hdsc
cargo check --target thumbv7em-none-eabi
cd ..
git add embassy-hdsc/src/usart/
git commit -m "feat(hdsc): add async interrupt-driven USART with ring buffer"
```

---

### Task 13: EXTI — External interrupt module

**Files:**
- Create: `embassy/embassy-hdsc/src/exti.rs`
- Modify: `embassy/embassy-hdsc/src/lib.rs`

Reference: `hdsc/drivers/interrupt_controller/intc_exti_hc32.c`, `hdsc/soc/hdsc/hc32/hc32f4xx/ll/hc32f460_interrupt_ll.h`

- [x] **Step 1: Write `src/exti.rs`**

Create `embassy/embassy-hdsc/src/exti.rs`:

```rust
use core::future::poll_fn;
use core::task::Poll;

use embassy_sync::waitcell::WaitCell;

use crate::intc;

const INTC_BASE: u32 = 0x4005_1000;
const EIRQCR0: u32 = INTC_BASE + 0x0000; // EXTI config registers (16 × 4 bytes) — verify offset from SVD
const EIFR: u32 = INTC_BASE + 0x0004;    // EXTI interrupt flag register — verify offset
const EICLR: u32 = INTC_BASE + 0x0008;   // EXTI interrupt clear register — verify offset

const NUM_EXTI_LINES: usize = 16;

static EXTI_WAKERS: [WaitCell; NUM_EXTI_LINES] = [const { WaitCell::new() }; NUM_EXTI_LINES];

#[derive(Clone, Copy, Debug)]
pub enum ExtiTrigger {
    RisingEdge = 0,
    FallingEdge = 1,
    BothEdges = 2,
    LowLevel = 3,
}

/// Configure an EXTI line trigger and enable it.
pub fn configure(line: u8, trigger: ExtiTrigger) {
    assert!(line < 16);

    unsafe {
        let cr_addr = (EIRQCR0 + (line as u32) * 4) as *mut u32;
        let mut val = core::ptr::read_volatile(cr_addr);
        // Clear trigger bits and filter
        val &= !0x3F;
        // Set trigger mode (bits [1:0])
        val |= (trigger as u32) & 0x3;
        // Enable filter with PCLK3/1 (bits [3:2] = filter clock, bit [4] = filter enable)
        val |= (1 << 4) | (1 << 2);
        core::ptr::write_volatile(cr_addr, val);
    }

    // Enable this line on the shared EXTI IRQ (128)
    intc::exti_enable(line);
}

/// Wait for an EXTI event on the given line.
pub async fn wait_for_event(line: u8) {
    assert!(line < 16);

    // Clear any pending flag
    unsafe {
        core::ptr::write_volatile(EICLR as *mut u32, 1 << line);
    }

    poll_fn(|cx| {
        let flags = unsafe { core::ptr::read_volatile(EIFR as *const u32) };
        if flags & (1 << line) != 0 {
            unsafe { core::ptr::write_volatile(EICLR as *mut u32, 1 << line); }
            return Poll::Ready(());
        }
        EXTI_WAKERS[line as usize].register(cx.waker());
        let flags = unsafe { core::ptr::read_volatile(EIFR as *const u32) };
        if flags & (1 << line) != 0 {
            unsafe { core::ptr::write_volatile(EICLR as *mut u32, 1 << line); }
            return Poll::Ready(());
        }
        Poll::Pending
    })
    .await;
}

/// EXTI shared interrupt handler — call from NVIC IRQ 128 handler.
pub fn on_interrupt() {
    let flags = unsafe { core::ptr::read_volatile(EIFR as *const u32) };
    for line in 0..16u8 {
        if flags & (1 << line) != 0 {
            unsafe { core::ptr::write_volatile(EICLR as *mut u32, 1 << line); }
            EXTI_WAKERS[line as usize].wake();
        }
    }
}
```

**EIRQCR/EIFR/EICLR register offsets must be verified from SVD** (search the PAC for `EIRQCR`, `EIFR`, `EICLR` in the INTC peripheral block). The offsets above are placeholders.

- [x] **Step 2: Add to `lib.rs` and bind interrupt**

```rust
#[cfg(exti)]
pub mod exti;
```

The EXTI handler must be bound to NVIC IRQ 128:

```rust
// In the init() or user code:
// #[no_mangle] unsafe extern "C" fn Int128_Handler() { exti::on_interrupt(); }
```

- [x] **Step 3: Commit**

```bash
cd embassy
git add embassy-hdsc/src/exti.rs embassy-hdsc/src/lib.rs
git commit -m "feat(hdsc): add EXTI async edge/level detection on shared IRQ 128"
```

---

## Phase 3 — Application-Required Peripherals

### Task 14: I2S driver (DMA-backed)

**Files:**
- Create: `embassy/embassy-hdsc/src/i2s.rs`
- Modify: `embassy/embassy-hdsc/src/lib.rs`

HC32F460 I2S shares the SPI peripheral block (I2S1-4 are modes of SPI1-4). The Zephyr driver uses DMA for audio data transfer.

- [x] **Step 1: Write `src/i2s.rs`**

Create `embassy/embassy-hdsc/src/i2s.rs` with:
- `Instance` trait for I2S1-4 (base addresses match SPI1-4 from SVD)
- `Config` struct: sample rate, data format (16/24/32-bit), channel count, master/slave
- `I2s<'d, T, C>` driver struct taking an I2S instance and DMA channel
- `start_tx()` method that configures DMA for circular buffer TX
- `start_rx()` method for DMA RX
- Register init sequence from `hdsc/drivers/i2s/` (or SPI registers in I2S mode)

Key register differences from SPI mode: CR1 I2S mode enable bit, I2SCFGR register for standard/format, I2SPR for prescaler.

**Verify register layout from SVD** — search for `I2S` or `SPI1` peripheral and check if I2S-specific registers exist.

This is a complex driver. The implementation should:
1. Enable peripheral clock (same FCG as SPI)
2. Configure I2S mode in the SPI/I2S registers
3. Set up DMA with appropriate AOS trigger source
4. Provide async `write()` / `read()` methods using DMA transfers

- [x] **Step 2: Add to `lib.rs`, build, commit**

```bash
cd embassy
git add embassy-hdsc/src/i2s.rs embassy-hdsc/src/lib.rs
git commit -m "feat(hdsc): add I2S DMA-backed audio driver"
```

---

### Task 15: Watchdog driver (WDT + SWDT)

**Files:**
- Create: `embassy/embassy-hdsc/src/wdg.rs`
- Modify: `embassy/embassy-hdsc/src/lib.rs`

- [x] **Step 1: Write `src/wdg.rs`**

Create `embassy/embassy-hdsc/src/wdg.rs`:

```rust
use embassy_hal_internal::{Peri, PeripheralType};

// WDT registers (from SVD)
const WDT_BASE: u32 = 0x4004_9000; // Verify from SVD
const WDT_CR: u32 = WDT_BASE + 0x00;
const WDT_SR: u32 = WDT_BASE + 0x04;
const WDT_RR: u32 = WDT_BASE + 0x08; // Refresh register

// SWDT (Special Watchdog) — separate peripheral
const SWDT_BASE: u32 = 0x4004_9400; // Verify from SVD
const SWDT_CR: u32 = SWDT_BASE + 0x00;
const SWDT_SR: u32 = SWDT_BASE + 0x04;
const SWDT_RR: u32 = SWDT_BASE + 0x08;

const WDT_REFRESH_KEY1: u32 = 0x0123;
const WDT_REFRESH_KEY2: u32 = 0x3210;

pub struct Wdt<'d> {
    _phantom: core::marker::PhantomData<&'d ()>,
}

impl<'d> Wdt<'d> {
    pub fn new(_wdt: Peri<'d, crate::chips::hc32f460::peripherals::WDT>) -> Self {
        Self { _phantom: core::marker::PhantomData }
    }

    /// Feed the watchdog (refresh).
    pub fn feed(&self) {
        unsafe {
            core::ptr::write_volatile(WDT_RR as *mut u32, WDT_REFRESH_KEY1);
            core::ptr::write_volatile(WDT_RR as *mut u32, WDT_REFRESH_KEY2);
        }
    }
}

pub struct Swdt<'d> {
    _phantom: core::marker::PhantomData<&'d ()>,
}

impl<'d> Swdt<'d> {
    pub fn new(_swdt: Peri<'d, crate::chips::hc32f460::peripherals::SWDT>) -> Self {
        Self { _phantom: core::marker::PhantomData }
    }

    pub fn feed(&self) {
        unsafe {
            core::ptr::write_volatile(SWDT_RR as *mut u32, WDT_REFRESH_KEY1);
            core::ptr::write_volatile(SWDT_RR as *mut u32, WDT_REFRESH_KEY2);
        }
    }
}
```

**Note:** WDT configuration on HC32F460 is typically done via ICG (Initial Configuration) at flash offset 0x400, not at runtime. The driver here is for feeding only. If runtime configuration is needed, add ICG-aware setup.

- [x] **Step 2: Add to `lib.rs`, build, commit**

```bash
cd embassy
git add embassy-hdsc/src/wdg.rs embassy-hdsc/src/lib.rs
git commit -m "feat(hdsc): add WDT and SWDT watchdog drivers"
```

---

### Task 16: TRNG (True Random Number Generator)

**Files:**
- Create: `embassy/embassy-hdsc/src/rng.rs`
- Modify: `embassy/embassy-hdsc/src/lib.rs`

- [x] **Step 1: Write `src/rng.rs`**

Create `embassy/embassy-hdsc/src/rng.rs`:

```rust
use embassy_hal_internal::{Peri, PeripheralType};
use crate::rcc;

// TRNG registers (from SVD)
const TRNG_BASE: u32 = 0x4004_2000; // Verify from SVD
const TRNG_CR: u32 = TRNG_BASE + 0x00;
const TRNG_MR: u32 = TRNG_BASE + 0x04;
const TRNG_DR0: u32 = TRNG_BASE + 0x08;
const TRNG_DR1: u32 = TRNG_BASE + 0x0C;

// FCG register for TRNG
const TRNG_FCG: u32 = 0x4004_8008; // FCG2 — verify
const TRNG_FCG_BIT: u32 = 1 << 10; // Verify from DTS

const CR_EN: u32 = 1 << 0;
const CR_RUN: u32 = 1 << 1;

pub struct Rng<'d> {
    _phantom: core::marker::PhantomData<&'d ()>,
}

impl<'d> Rng<'d> {
    pub fn new(_rng: Peri<'d, crate::chips::hc32f460::peripherals::RNG>) -> Self {
        rcc::enable_peripheral(TRNG_FCG, TRNG_FCG_BIT);

        unsafe {
            // Configure: shift count, load new seed
            core::ptr::write_volatile(TRNG_MR as *mut u32, 0x03); // CNT = 64, default
            core::ptr::write_volatile(TRNG_CR as *mut u32, CR_EN);
        }

        Self { _phantom: core::marker::PhantomData }
    }

    /// Generate a random u32. Blocks until generation is complete.
    pub fn random_u32(&self) -> u32 {
        unsafe {
            // Start generation
            let cr = core::ptr::read_volatile(TRNG_CR as *const u32);
            core::ptr::write_volatile(TRNG_CR as *mut u32, cr | CR_RUN);

            // Wait for completion (RUN bit clears)
            while core::ptr::read_volatile(TRNG_CR as *const u32) & CR_RUN != 0 {}

            core::ptr::read_volatile(TRNG_DR0 as *const u32)
        }
    }

    /// Generate a random u64.
    pub fn random_u64(&self) -> u64 {
        unsafe {
            let cr = core::ptr::read_volatile(TRNG_CR as *const u32);
            core::ptr::write_volatile(TRNG_CR as *mut u32, cr | CR_RUN);
            while core::ptr::read_volatile(TRNG_CR as *const u32) & CR_RUN != 0 {}

            let lo = core::ptr::read_volatile(TRNG_DR0 as *const u32) as u64;
            let hi = core::ptr::read_volatile(TRNG_DR1 as *const u32) as u64;
            (hi << 32) | lo
        }
    }

    /// Fill a buffer with random bytes.
    pub fn fill_bytes(&self, buf: &mut [u8]) {
        let mut i = 0;
        while i < buf.len() {
            let val = self.random_u32();
            let bytes = val.to_le_bytes();
            let remaining = buf.len() - i;
            let copy_len = remaining.min(4);
            buf[i..i + copy_len].copy_from_slice(&bytes[..copy_len]);
            i += copy_len;
        }
    }
}
```

- [x] **Step 2: Add to `lib.rs`, build, commit**

```bash
cd embassy
git add embassy-hdsc/src/rng.rs embassy-hdsc/src/lib.rs
git commit -m "feat(hdsc): add TRNG hardware random number generator driver"
```

---

### Task 17: CRC hardware accelerator

**Files:**
- Create: `embassy/embassy-hdsc/src/crc.rs`
- Modify: `embassy/embassy-hdsc/src/lib.rs`

- [x] **Step 1: Write `src/crc.rs`**

Create `embassy/embassy-hdsc/src/crc.rs`:

```rust
use embassy_hal_internal::{Peri, PeripheralType};
use crate::rcc;

// CRC registers (from SVD)
const CRC_BASE: u32 = 0x4004_8400; // Verify from SVD
const CRC_CR: u32 = CRC_BASE + 0x00;
const CRC_RESLT: u32 = CRC_BASE + 0x04;
const CRC_DAT0: u32 = CRC_BASE + 0x10;

pub struct Crc<'d> {
    _phantom: core::marker::PhantomData<&'d ()>,
}

impl<'d> Crc<'d> {
    pub fn new(_crc: Peri<'d, crate::chips::hc32f460::peripherals::CRC>) -> Self {
        // CRC may not need FCG gating — verify from DTS/datasheet
        Self { _phantom: core::marker::PhantomData }
    }

    /// Calculate CRC-32 over a buffer.
    pub fn calculate_crc32(&self, data: &[u8]) -> u32 {
        unsafe {
            // Configure for CRC-32
            core::ptr::write_volatile(CRC_CR as *mut u32, 0x01); // CRC32 mode, reset

            for &byte in data {
                core::ptr::write_volatile(CRC_DAT0 as *mut u8, byte);
            }

            core::ptr::read_volatile(CRC_RESLT as *const u32)
        }
    }

    /// Calculate CRC-16 over a buffer.
    pub fn calculate_crc16(&self, data: &[u8]) -> u16 {
        unsafe {
            core::ptr::write_volatile(CRC_CR as *mut u32, 0x00); // CRC16 mode, reset

            for &byte in data {
                core::ptr::write_volatile(CRC_DAT0 as *mut u8, byte);
            }

            core::ptr::read_volatile(CRC_RESLT as *const u32) as u16
        }
    }
}
```

- [x] **Step 2: Add to `lib.rs`, build, commit**

```bash
cd embassy
git add embassy-hdsc/src/crc.rs embassy-hdsc/src/lib.rs
git commit -m "feat(hdsc): add CRC hardware accelerator driver"
```

---

## Phase 4 — Bus Peripherals & Storage

### Task 18: SPI driver

**Files:**
- Create: `embassy/embassy-hdsc/src/spi/mod.rs`
- Modify: `embassy/embassy-hdsc/src/lib.rs`

Reference: `hdsc/drivers/spi/spi_hc32.c`, `embassy-mcxa/src/spi/`

- [x] **Step 1: Write `src/spi/mod.rs`**

Create `embassy/embassy-hdsc/src/spi/mod.rs` with:
- `Instance` trait for SPI1, SPI3 (base addresses from SVD)
- `Config`: clock polarity, phase, bit order, frequency
- `Spi<'d, T>` driver with blocking `transfer()`, `write()`, `read()` methods
- SPI clock enable via FCG1 (bit positions from DTS `clocks` property)
- Pin configuration for SCK, MOSI, MISO with appropriate alt-functions
- `embedded_hal::spi::SpiBus` trait implementation

Key register setup from LL header:
- CR1: SPE (enable), MSTR (master), CPOL, CPHA, LSBF, MBR (baud rate prescaler)
- DR: 16-bit data register
- SR: RDFF (RX full), TDFE (TX empty), BSY (busy)

For async/DMA mode, add a second constructor that takes DMA channel peripherals and uses the DMA module from Task 11.

- [x] **Step 2: Add to `lib.rs`, implement `SpiBus` trait, build, commit**

```bash
cd embassy
git add embassy-hdsc/src/spi/ embassy-hdsc/src/lib.rs
git commit -m "feat(hdsc): add SPI master driver with blocking and DMA modes"
```

---

### Task 19: I2C driver

**Files:**
- Create: `embassy/embassy-hdsc/src/i2c/mod.rs`
- Modify: `embassy/embassy-hdsc/src/lib.rs`

Reference: `hdsc/drivers/i2c/i2c_hc32.c`, `embassy-mcxa/src/i2c/`

- [x] **Step 1: Write `src/i2c/mod.rs`**

Create `embassy/embassy-hdsc/src/i2c/mod.rs` with:
- `Instance` trait for I2C1, I2C3 (base addresses from SVD)
- `Config`: speed (100kHz standard, 400kHz fast)
- `I2c<'d, T>` driver with blocking `write()`, `read()`, `write_read()` methods
- CCR (clock control register) calculation from PCLK3 frequency
- Start/stop/restart condition generation
- `embedded_hal::i2c::I2c` trait implementation

For async mode, use interrupt-driven state machine (start → addr → data → stop, waking between phases).

- [x] **Step 2: Add to `lib.rs`, implement traits, build, commit**

```bash
cd embassy
git add embassy-hdsc/src/i2c/ embassy-hdsc/src/lib.rs
git commit -m "feat(hdsc): add I2C master driver with blocking and async modes"
```

---

### Task 20: Flash driver

**Files:**
- Create: `embassy/embassy-hdsc/src/flash/mod.rs`
- Modify: `embassy/embassy-hdsc/src/lib.rs`

Reference: `hdsc/drivers/flash/` (if exists), EFM registers from SVD

- [x] **Step 1: Write `src/flash/mod.rs`**

Create `embassy/embassy-hdsc/src/flash/mod.rs` with:
- EFM (Embedded Flash Module) register access: unlock, program, erase, lock
- `Flash<'d>` driver struct
- `embedded_storage::NorFlash` and `ReadStorage` trait implementations
- Sector size: 8KB, program unit: 4 bytes, erase value: 0xFF
- MCUBoot partition awareness: slot0 offset configurable via feature

Key sequence for sector erase:
1. `EFM_FAPRT` unlock (write 0x0123 then 0x3210)
2. Set `EFM_FWMC` for erase mode
3. Write 0x1 to any address in the target sector
4. Wait for `EFM_FSR.RDY` == 1
5. Clear erase mode
6. Lock `EFM_FAPRT`

Key sequence for 4-byte program:
1. Unlock EFM
2. Set program mode in `EFM_FWMC`
3. Write 4 bytes to target address
4. Wait for RDY
5. Clear program mode, lock

- [x] **Step 2: Add to `lib.rs`, implement traits, build, commit**

```bash
cd embassy
git add embassy-hdsc/src/flash/ embassy-hdsc/src/lib.rs
git commit -m "feat(hdsc): add internal flash driver with NorFlash trait, MCUBoot partition support"
```

---

## Validation & Integration

### Task 21: Full build validation

**Files:** (no new files — validation only)

- [x] **Step 1: Build the HAL crate with all features**

```bash
cd embassy/embassy-hdsc
cargo build --target thumbv7em-none-eabi --features "hc32f460,time-driver-timera1,defmt"
```

Expected: clean build with no errors.

- [x] **Step 2: Run clippy**

```bash
cargo clippy --target thumbv7em-none-eabi --features "hc32f460,time-driver-timera1,defmt" -- -D warnings
```

Expected: no warnings. Fix any that appear.

- [x] **Step 3: Check formatting**

```bash
cargo fmt -- --check
```

Expected: no formatting issues.

- [x] **Step 4: Build all examples**

```bash
cd embassy/examples/hc32f460
cargo build --release
```

Expected: all example binaries compile.

- [x] **Step 5: Commit any fixes**

```bash
cd embassy
git add -A
git commit -m "fix(hdsc): address clippy warnings and formatting issues"
```

---

### Task 22: Add example for each new driver

**Files:**
- Create: `embassy/examples/hc32f460/src/bin/i2s_audio.rs`
- Create: `embassy/examples/hc32f460/src/bin/spi_flash.rs`
- Create: `embassy/examples/hc32f460/src/bin/i2c_eeprom.rs`
- Create: `embassy/examples/hc32f460/src/bin/watchdog.rs`

- [x] **Step 1: Write examples exercising each Phase 3/4 driver**

Each example should:
1. Call `embassy_hdsc::init(Config::default())`
2. Create the driver with appropriate pins
3. Perform a basic operation (read/write/transfer)
4. Print results via defmt

- [x] **Step 2: Build all examples and commit**

```bash
cd embassy/examples/hc32f460
cargo build --release
cd ../../..
git add embassy/examples/hc32f460/
git commit -m "feat(examples): add I2S, SPI, I2C, watchdog examples for HC32F460"
```

---

## Summary: Task Dependency Graph

```
Task 1 (PAC) ──→ Task 2 (scaffold) ──→ Task 3 (chip def) ──→ Task 4 (INTC)
                                                            ├──→ Task 5 (RCC)
                                                            └──→ Task 6 (GPIO)
                                                                    │
Task 7 (USART blocking) ←──────────────────────────────────────────┘
Task 8 (examples) ←── Task 7
                                                                    
Task 9 (init expand) ←── Tasks 4,5,6
Task 10 (time driver) ←── Tasks 4,5
Task 11 (DMA) ←── Tasks 4,5
Task 12 (USART async) ←── Tasks 7,11
Task 13 (EXTI) ←── Task 4

Task 14 (I2S) ←── Task 11
Task 15 (WDT) ←── Task 5
Task 16 (TRNG) ←── Task 5
Task 17 (CRC) ←── Task 2

Task 18 (SPI) ←── Tasks 6,11
Task 19 (I2C) ←── Tasks 6,5
Task 20 (Flash) ←── Task 5

Task 21 (validation) ←── all above
Task 22 (examples) ←── Tasks 14-20
```

**Parallelizable groups:**
- After Task 6: Tasks 7, 10, 11, 13 can proceed in parallel
- After Task 11: Tasks 12, 14, 18 can proceed in parallel
- Tasks 15, 16, 17 are independent of each other
