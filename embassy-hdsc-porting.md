# Embassy HDSC HC32F460 Porting Design

## 1. Goals

- Create `embassy-hdsc`, a minimal embassy-stm32-like HAL for the HC32F460 (Cortex-M4F, target `thumbv7em-none-eabi`)
- Support all drivers provided by the HC32F460 Zephyr driver at `$project_root/hdsc`
- Provide a similar API surface to `embassy-stm32`, implementing traits from `embedded-hal` 1.0 and `embedded-hal-async`
- Run on any executor (no executor coupling)
- Flexible configuration system supporting variant MCUs and boards (at least `hc32f460_c1` and `hc32f460_xlr_gc2`)
- Support both standalone and bootloader (MCUBoot) modes

## 2. Reference Materials

| Source | Location |
|---|---|
| HC32F460 Datasheet | `$project_root/hdsc/Docs/HC32F460DatasheetRev1.3.pdf` |
| HC32F460 Reference Manual | `$project_root/hdsc/Docs/HC32F460UserManualRev1.21.pdf` |
| HC32F460 Zephyr driver (C) | `$project_root/hdsc/` |
| Zephyr DTS (SoC + boards) | `$project_root/hdsc/dts/arm/hdsc/f4/hc32f460.dtsi`, `$project_root/hdsc/boards/` |
| LL headers (register defs) | `$project_root/hdsc/soc/hdsc/hc32/hc32f4xx/ll/` |
| `embassy-stm32` (complex ref) | `$project_root/embassy/embassy-stm32/` |
| `embassy-mcxa` (simple ref) | `$project_root/embassy/embassy-mcxa/` |
| HC32F460 SVD (official, from IDE) | `$project_root/platform-hc32f46x/misc/svd/HDSC_HC32F460.svd` |
| platform-hc32f46x (PlatformIO) | `$project_root/platform-hc32f46x/` — contains SVD, board def, build scripts |

## 3. HC32F460 Hardware Summary (from DTS + LL headers + SVD)

- **Core**: ARM Cortex-M4F @ 200 MHz, 4-bit NVIC priority, MPU, FPU
- **Flash**: Up to 512 KB @ 0x00000000, write-block-size 4 bytes, ICG config @ 0x400
- **SRAM**: 192 KB @ 0x1FFF8000
- **GPIO (PORT)**: Ports A–E, H (16 pins each), pin lock/unlock, alt-function, pull-up (no pull-down) — 206 registers in SVD
- **Clock (MSTP/SYSREG)**: HSE, HSI(16M), MSI(8M), LSI(32K), LSE(32768), MPLL, UPLL; bus prescalers HCLK, EXCLK, PCLK0–4
- **Peripheral clock gating (MSTP)**: FCG0–FCG3 registers (bit-clear = enable)
- **Interrupt controller (INTC)**: 143 IRQ lines, 170 registers; SEL0–SEL127 (1:1 mapping), VSSEL128–VSSEL143 (shared/bitmask); EXTI on 16 lines with edge/level trigger
- **USART**: 4 units (USART1–4), 7 registers each, err/rxne/txe/txc interrupts + DMA
- **SPI**: 4 units (SPI1–4, per SVD; SPI1+SPI3 used in Zephyr DTS), DMA support
- **I2C**: 3 units (I2C1–3, per SVD; I2C1+I2C3 used in Zephyr DTS), interrupt-driven
- **I2S**: 4 units (I2S1–4, per SVD; I2S3 used in Zephyr DTS), DMA-backed
- **DMA**: 2 controllers (DMA1, DMA2), 4 channels each, event-trigger via AOS
- **Timer0**: 2 units (TMR01, TMR02) — basic timers
- **Timer4**: 3 units (TMR41–43) + TMR4_CR control — motor/PWM timers
- **Timer6**: 3 units (TMR61–63) + TMR6_CR control — advanced timers
- **TimerA**: 6 units (TMRA1–6) — general-purpose timers, 16-bit, PWM capable
- **ADC**: 2 units (ADC1, ADC2)
- **Flash controller (EFM)**: Sector erase, program, cache
- **RTC**: Real-time clock with LSE/LRC source
- **Watchdog (WDT + SWDT)**: Standard + Special watchdog
- **TRNG**: True random number generator
- **AES**: Hardware AES encryption engine
- **HASH**: Hardware hash accelerator
- **CRC**: Hardware CRC calculator
- **CAN**: 1 unit
- **QSPI**: Quad-SPI for external NOR flash
- **SDIO**: 2 units (SDIOC1, SDIOC2)
- **USB**: USB Full-Speed (USBFS)
- **OTS**: On-chip temperature sensor
- **CMP**: 3 comparator units
- **DCU**: 4 data computation units
- **EMB**: 4 emergency brake units
- **FCM**: Frequency clock measurement
- **KEYSCAN**: Key matrix scanning
- **WKTM**: Wakeup timer
- **SRAMC**: SRAM controller (ECC, wait states)
- **MPU**: Memory protection unit registers
- **DBGC**: Debug controller
- **PERIC**: Peripheral interconnect control

## 4. Design Decisions

---

### 4.1 PAC (Peripheral Access Crate) Strategy

The PAC provides raw register access. `embassy-stm32` uses `stm32-metapac` (code-generated from SVD/YAML metadata via `chiptool`).

**Available resource**: An official HC32F460 SVD file exists at `platform-hc32f46x/misc/svd/HDSC_HC32F460.svd` (extracted from HDSC IDE support package Rev1.0.8). Analysis shows:
- **74 peripheral instances** (42 base + 32 derived)
- **1226 register definitions**, **5637 field definitions**
- Full coverage: ADC, AES, CAN, DMA, EFM, GPIO (PORT), I2C, I2S, INTC, QSPI, RTC, SDIO, SPI, SRAM, Timer0/4/6/A, TRNG, USART, USB, WDT, etc.
- **Gap**: No `<interrupt>` definitions in the SVD (HC32F460's INTC multiplexer doesn't fit the standard SVD interrupt model — interrupt routing must be handled separately)

| Option | Description | Pros | Cons |
|---|---|---|---|
| **A. Hand-write a minimal PAC** | Define register structs directly in the crate, translating from LL headers (`hc32f460_*.h`) | Full control; no tooling dependency; exact match to Zephyr driver | Labor-intensive (1226 registers); no auto-validation; must manually keep in sync |
| **B. Use svd2rust with the existing SVD** | Generate PAC from `HDSC_HC32F460.svd` using `svd2rust` | Standard Rust ecosystem; auto-generated from official source; 74 peripherals for free | svd2rust output style differs from embassy's `chiptool`-style PAC; may need SVD patching (missing interrupts, descriptions are stubs like "desc CR0"); adds build dependency |
| **C. Use chiptool to convert SVD → YAML → PAC** | Convert the SVD to chiptool YAML, then generate embassy-style PAC with typed field accessors | Identical PAC style to `stm32-metapac`; best-in-class API (`w.set_field()`, `r.field()`); can fix SVD gaps in YAML | Requires chiptool setup + SVD→YAML conversion effort; YAML needs manual enrichment for interrupt mapping and enum values |
| **D. Hybrid: svd2rust PAC crate + hand-written interrupt layer** | Generate a standalone `hc32f460-pac` crate with svd2rust, add INTC interrupt mapping on top | Clean separation; SVD-generated registers are complete; interrupt layer matches our Zephyr knowledge | Two layers of abstraction; svd2rust API not as ergonomic as chiptool |

**Decision: Option B — svd2rust with the existing SVD (revised from original Option A)**

Rationale: The official SVD provides 1226 registers with 5637 fields — generating this is far preferable to hand-writing. We use `svd2rust` to create a standalone `hc32f460-pac` crate, then:
1. **Patch the SVD** before generation to fix known issues (add meaningful field descriptions where possible, fix any register size/access errors found during validation)
2. **Add interrupt definitions manually** in the PAC as a supplementary module (since SVD lacks `<interrupt>` elements and the INTC mux model is non-standard)
3. Use the generated PAC as a normal dependency (`hc32f460-pac`) in `embassy-hdsc`

This gives us complete register coverage immediately while keeping the interrupt routing layer hand-written to match the HC32F460's unique INTC architecture. The SVD source is authoritative (from HDSC's own IDE package).

If we later want the embassy-style `chiptool` PAC (Option C), we can convert — the SVD serves as a validated starting point for YAML extraction.

---

### 4.2 Chip/Board Configuration System

`embassy-stm32` uses Cargo features per chip (1500+ features) driving a massive `build.rs` that reads `stm32-metapac` metadata. `embassy-mcxa` uses 2 family features (`mcxa2xx` / `mcxa5xx`) with chip-specific modules.

| Option | Description | Pros | Cons |
|---|---|---|---|
| **A. Feature-per-chip (stm32-style)** | `hc32f460xe`, `hc32f460xc`, `hc32f4a0pi`, etc. as Cargo features, build.rs sets cfg flags | Scales to many chips; compile-time peripheral selection | Overkill for 2–3 chips; complex build.rs |
| **B. Feature-per-family (mcxa-style)** | `hc32f460` and `hc32f4a0` as features, chip-specific modules with different `Peripherals` | Simple; matches our scope | Slight code duplication between families |
| **C. Single-chip, cfg for variants** | One feature for the whole crate, use `cfg` only for flash/RAM size variants (`xe` vs `xc`) | Simplest possible | Doesn't extend well to HC32F4A0 |

**Decision: Option B — Feature-per-family**

Use `hc32f460` and (future) `hc32f4a0` as Cargo features. Each family gets a chip module (like `embassy-mcxa/src/chips/`) defining `Peripherals`, `peripherals!()` macro call, `init()`, and interrupt list. Board-level config (pin mappings, clock settings, flash partitions) lives in user application code, not in the HAL — matching embassy convention.

---

### 4.3 Peripheral Singleton System

| Option | Description | Pros | Cons |
|---|---|---|---|
| **A. Use `embassy_hal_internal::peripherals!()` macro** | Same as embassy-stm32 and embassy-mcxa | Battle-tested; automatic `Peri<'d, T>` support; works with `bind_interrupts!` | Must list all singletons manually |
| **B. Custom singleton system** | Hand-roll singleton types | Full control | Reinvents the wheel; won't interop with embassy ecosystem |

**Decision: Option A — Use `embassy_hal_internal::peripherals!()`**

Define singletons for all GPIO pins (PA0–PA15, PB0–PB15, ..., PH2), all peripheral instances (USART1–4, SPI1, SPI3, I2C1, I2C3, DMA1, DMA2, I2S3, TIMERA1, RTC, RNG, FLASH, WDG, SWDG, ADC), and DMA channels (DMA1_CH0–CH3, DMA2_CH0–CH3).

---

### 4.4 Interrupt Architecture

HC32F460 has a unique interrupt multiplexing system:
- **IRQ 0–127**: Configurable via `SEL` registers — each IRQ line can be mapped to one peripheral interrupt source (1:1 mapping via the INTC SEL register)
- **IRQ 128–143**: Shared vectors — each uses `VSSEL` bitmask register to enable multiple sources on one vector

The Zephyr driver handles this in `soc.c` via `hc32_irq_register()` and `hc32_irq_register_shared()`.

| Option | Description | Pros | Cons |
|---|---|---|---|
| **A. Static mapping at compile time** | Assign fixed IRQ numbers to each peripheral in the PAC, matching the Zephyr DTS `interrupts` property | Simple; known working (same as Zephyr); deterministic | Wastes some IRQ slots if not all peripherals are used |
| **B. Dynamic mapping at runtime** | Allocate IRQ→source mappings in `init()` based on which peripherals are actually used | Optimal IRQ usage | Complex; runtime overhead; harder to debug |
| **C. Hybrid: static defaults + VSSEL for shared** | Use static 1:1 mapping for IRQ 0–127 (matching Zephyr DTS), configure VSSEL registers for IRQ 128–143 as needed | Matches hardware design intent; compatible with existing firmware | Slightly more init code for shared vectors |

**Decision: Option C — Hybrid static + VSSEL**

Replicate the IRQ assignments from `hc32f460.dtsi` as constants in the PAC. During `init()`, write SEL registers for used peripherals and VSSEL registers for shared vectors. The `bind_interrupts!` macro will use the IRQ names (e.g., `USART1_RXNE`, `DMA1_TC0`). We'll define interrupt handler stubs that the INTC dispatch can route through.

Implementation detail: Create an `intc` module that:
1. On init, writes `INTC.SELn = source` for each 1:1 mapped peripheral interrupt
2. For shared IRQs (128–143), sets the VSSEL bitmask and dispatches to the right handler by checking interrupt flags

---

### 4.5 Clock / RCC Module

The HC32F460 clock tree:
- Sources: HSE, HSI(16M), MSI(8M), LSI(32K), LSE(32768)
- PLLs: MPLL (M/N/P/Q/R dividers), UPLL (M/N/P/Q/R dividers)
- System clock from MPLL output
- Bus prescalers: HCLK, EXCLK, PCLK0–PCLK4
- Peripheral clock gating via FCG0–FCG3 (write 0 to enable, 1 to disable)

| Option | Description | Pros | Cons |
|---|---|---|---|
| **A. Full runtime clock config (stm32-style)** | `rcc::Config` struct with PLL params, prescalers; computed at init | Flexible; user can tune clocks | More code for validation |
| **B. Fixed clock presets** | Provide named presets (e.g., `hse_200mhz`, `hsi_16mhz`) | Simple; less error-prone | Less flexible |
| **C. Config struct with defaults** | `rcc::Config` with builder pattern, sane defaults matching the Zephyr board config | Flexible + easy to use | Medium complexity |

**Decision: Option C — Config struct with defaults**

```rust
pub struct Config {
    pub hse_frequency: Option<u32>,  // None = disabled
    pub mpll: Option<PllConfig>,     // MPLL M/N/P/Q/R
    pub upll: Option<PllConfig>,     // UPLL M/N/P/Q/R
    pub sysclk_source: SysclkSource, // HSI, HSE, MPLL
    pub hclk_prescaler: Prescaler,
    pub pclk0_prescaler: Prescaler,
    pub pclk1_prescaler: Prescaler,
    pub pclk2_prescaler: Prescaler,
    pub pclk3_prescaler: Prescaler,
    pub pclk4_prescaler: Prescaler,
    pub exclk_prescaler: Prescaler,
}
```

Default matches `hc32f460_c1` board: HSE=8MHz, MPLL(M=1,N=50,P=2,Q=2,R=2)→200MHz, prescalers 1/2/4/4/2/2.

The `rcc` module will:
1. Configure SRAM wait cycles and flash latency (from `hdsc_hc32f4_memory_init`)
2. Enable HSE/PLL, set prescalers, switch system clock
3. Store computed frequencies for driver use (`get_freqs()`)
4. Provide `enable_peripheral()` / `disable_peripheral()` to manipulate FCG registers

---

### 4.6 GPIO Module

HC32F460 GPIO is simpler than STM32: modes are Input/Output/Analog/AltFunction, output types Push-Pull/OpenDrain, pull-up only (no pull-down), pin lock/unlock mechanism, 16 EXTI lines with edge/level trigger.

| Option | Description | Pros | Cons |
|---|---|---|---|
| **A. Mirror embassy-stm32 gpio.rs** | `Flex`, `Input`, `Output`, `OutputOpenDrain` types; `Pin` trait | API parity with embassy-stm32 | Must adapt for HC32 differences (no pull-down, lock/unlock) |
| **B. Simplified GPIO module** | Fewer types, direct register manipulation | Simpler code | Less compatible with embassy-stm32 examples |

**Decision: Option A — Mirror embassy-stm32 gpio.rs with HC32 adaptations**

- `Pull` enum: `None`, `Up` (no `Down` — return error or silently ignore)
- `Speed` not applicable on HC32F460 — omit or stub
- Pin lock/unlock: wrap all GPIO register writes in `LL_GPIO_Unlock()` / `LL_GPIO_Lock()` blocks within critical sections
- Alt-function: `set_as_af(af: u8)` writing to the port's function select register
- EXTI: Separate `exti` module managing EIRQCR + EIFR registers, with async `wait_for_edge()` / `wait_for_level()`

Pin naming: `PA0`–`PA15`, `PB0`–`PB15`, ..., `PH2` (matching `gpioa`–`gpioh` from DTS, noting gpioh only has pins 0–2)

---

### 4.7 DMA Module

HC32F460 DMA: 2 controllers × 4 channels. Each channel has source/destination address, transfer control, and an AOS trigger source selector. DMA trigger sources are mapped by event number (e.g., SPI1_TX = 300, USART1_RX = 279).

| Option | Description | Pros | Cons |
|---|---|---|---|
| **A. Channel-based DMA (stm32-style)** | `DMA1_CH0`..`DMA2_CH3` singletons; drivers take `Peri<'d, AnyChannel>` | Type-safe channel ownership; matches embassy pattern | 8 channel singletons |
| **B. Request-based DMA** | Auto-allocate channels based on peripheral requests | More flexible | Complex; harder to debug; not embassy convention |

**Decision: Option A — Channel-based singletons**

Each channel is a singleton. Driver constructors accept optional DMA channel peripherals. The DMA module will:
1. Enable DMA clock (FCG0)
2. Configure AOS trigger source for each channel based on peripheral
3. Provide `Transfer` future for async DMA completion (interrupt on TC)
4. Map trigger source numbers from a lookup table (matching the Zephyr `dma_hc32_slots[]`)

---

### 4.8 USART Module

HC32F460 USART supports UART mode with interrupts (err/rxne/txe/txc) and optional DMA. The Zephyr driver uses interrupt-driven and async (DMA) APIs.

> **Known bug**: UART DMA mode has known issues on HC32F460 (data corruption / missed bytes in certain conditions). **DMA mode is excluded from implementation.** Only interrupt-driven operation is supported.

| Option | Description | Pros | Cons |
|---|---|---|---|
| **A. Blocking + Interrupt-async modes** | `Uart<'d, Blocking>` and `Uart<'d, Async>` via `mode::Mode`, async uses interrupts only | Implements `embedded_io::{Read,Write}` + async variants; avoids DMA bug | Two code paths; interrupt-driven RX needs ring buffer in ISR |
| **B. Blocking-only** | Only poll-based TX/RX | Simplest | No async support; CPU-bound |

**Decision: Option A — Blocking + Interrupt-async (no DMA)**

- `UartTx` / `UartRx` split types for independent half-duplex use
- Blocking mode: poll TXE/RXNE flags
- Async mode: **interrupt-driven only** — ISR fills a ring buffer on RXNE, wakes async reader; TX uses TXE interrupt to drain write buffer
- No DMA TX/RX paths (excluded due to known hardware bug)
- Baud rate calculation from PCLK1 frequency (matching `uart_hc32_set_baudrate` logic)
- Pin configuration via type-state: `new(usart, tx_pin, rx_pin, config)` with pinctrl alt-function

---

### 4.9 SPI Module

HC32F460 SPI: 2 units, master mode, DMA support, interrupt sources for TX/RX/error.

**Decision**: Mirror `embassy-stm32` SPI — `Spi<'d, Mode>` with blocking (polling) and async (DMA) modes. Implements `embedded_hal::spi::SpiBus` and async variant. CS is GPIO-managed by the user.

---

### 4.10 I2C Module

HC32F460 I2C: 2 units, master mode, interrupt-driven with start/address/data/stop phases. The Zephyr driver uses a state machine with semaphore synchronization.

**Decision**: Mirror `embassy-stm32` I2C — `I2c<'d, Mode>` with blocking and async (interrupt-driven) modes. Implements `embedded_hal::i2c::I2c`. The async path uses interrupt wakers for each phase transition.

---

### 4.11 Flash Module

HC32F460 internal flash: up to 512KB, sector size 8KB, program unit 4 bytes, erase value 0xFF. The EFM controller requires unlock/lock sequences.

**Decision**: Implement `embedded_storage::{ReadStorage, NorFlash}` and async variants. Support partition-aware operation for MCUBoot compatibility (slot0 at 0x8000, size 0x38000).

---

### 4.12 Time Driver

Embassy needs a time driver (1 MHz tick) backed by a hardware timer.

| Option | Description | Pros | Cons |
|---|---|---|---|
| **A. TimerA** | Use one TimerA unit (e.g., TIMERA1) as the time driver | Available on HC32F460; 16-bit with prescaler | Only 16-bit counter; needs overflow handling |
| **B. SysTick** | Use the Cortex-M SysTick timer | Always available; no peripheral consumed | 24-bit, wraps frequently at 200MHz; limited compare channels |
| **C. Timer4** | Use Timer4 (32-bit general-purpose timer if available) | 32-bit; less overflow | Timer4 may not exist on HC32F460 |

**Decision: Option A — TimerA as time driver**

Use TIMERA1 (or a configurable unit via Cargo feature) with interrupt-driven overflow counting. The `embassy-time-driver` trait implementation will provide 1 MHz ticks. This matches how `embassy-stm32` uses TIM2/TIM3 etc.

Cargo features: `time-driver-timera1` (default), with option for `time-driver-timera2`, etc.

---

### 4.13 Additional Drivers (Future / Not Currently Required)

Full peripheral inventory from SVD (74 instances). The peripherals below are **not needed for the current application** and are deferred to future phases:

| Driver | HC32 Peripheral(s) | Approach | Priority |
|---|---|---|---|
| **RTC** | RTC | Basic get/set time; alarm interrupt | Low |
| **ADC** | ADC1, ADC2 | Single-shot + scan modes; temperature via OTS | Low |
| **OTS** | OTS | On-chip temperature sensor (reads via ADC) | Low |
| **AES** | AES | Hardware encryption/decryption | Low |
| **HASH** | HASH | Hardware hash accelerator | Low |
| **CAN** | CAN | CAN 2.0 bus driver; `embedded-can` trait | Low |
| **QSPI** | QSPI | Quad-SPI for external NOR flash; memory-mapped reads | Medium |
| **SDIO** | SDIOC1, SDIOC2 | SD card / eMMC interface | Low |
| **USB** | USBFS | USB Full-Speed device; `embassy-usb-driver` trait | Medium |
| **Timer0** | TMR01, TMR02 | Basic timer, delay, counting | Low |
| **Timer4** | TMR41–43 | Motor control / advanced PWM | Low |
| **Timer6** | TMR61–63 | Advanced timer (capture/compare) | Low |
| **CMP** | CMP1–3 | Analog comparators | Low |
| **DCU** | DCU1–4 | Data computation unit | Low |
| **EMB** | EMB1–4 | Emergency brake for motor safety | Low |
| **FCM** | FCM | Frequency/clock measurement | Low |
| **KEYSCAN** | KEYSCAN | Key matrix scanning | Low |
| **WKTM** | WKTM | Low-power wakeup timer | Low |

---

## 5. Source Code Structure

```
$project_root/embassy/
├── hc32f460-pac/                   # SVD-generated PAC (separate crate)
│   ├── Cargo.toml
│   ├── build.rs                    # svd2rust generation (or pre-generated)
│   ├── svd/
│   │   ├── HDSC_HC32F460.svd      # Original SVD from HDSC IDE
│   │   └── HDSC_HC32F460.patched.svd  # Patched SVD (fixes applied)
│   ├── src/
│   │   └── lib.rs                  # svd2rust output (auto-generated register API)
│   └── device.x                    # Interrupt vector table (hand-written, since SVD has no interrupts)
│
├── embassy-hdsc/                   # HAL crate
│   ├── Cargo.toml
│   ├── build.rs                    # Memory.x generation, cfg flags
│   ├── README.md
│   ├── src/
│   │   ├── lib.rs                  # Crate root: feature gates, init(), Config, bind_interrupts!
│   │   ├── fmt.rs                  # defmt/log abstraction (copy from embassy-stm32)
│   │   ├── macros.rs               # Helper macros
│   │   ├── interrupt.rs            # INTC interrupt source mapping + SEL/VSSEL setup
│   │   ├── chips/                  # Chip-specific definitions
│   │   │   ├── mod.rs
│   │   │   └── hc32f460.rs         # Peripherals!, pin list, interrupt list, memory map
│   │   ├── rcc.rs                  # Clock configuration + peripheral gating
│   │   ├── gpio.rs                 # GPIO driver (Flex, Input, Output, Pin trait)
│   │   ├── exti.rs                 # EXTI async edge/level detection
│   │   ├── dma.rs                  # DMA channel management + Transfer future
│   │   ├── usart/
│   │   │   ├── mod.rs              # Uart, UartTx, UartRx
│   │   │   ├── buffered.rs         # Buffered UART (interrupt-driven ring buffer)
│   │   │   └── ringbuffered.rs     # DMA ring-buffered RX
│   │   ├── spi/
│   │   │   └── mod.rs              # SPI master driver
│   │   ├── i2c/
│   │   │   └── mod.rs              # I2C master driver
│   │   ├── i2s.rs                  # I2S driver
│   │   ├── flash/
│   │   │   └── mod.rs              # Internal flash driver
│   │   ├── timer/
│   │   │   └── mod.rs              # Timer/PWM driver
│   │   ├── time_driver.rs          # embassy-time-driver impl using TimerA
│   │   ├── rtc.rs                  # RTC driver
│   │   ├── rng.rs                  # RNG/TRNG driver
│   │   ├── wdg.rs                  # Watchdog driver
│   │   ├── aes.rs                  # AES hardware encryption
│   │   ├── hash.rs                 # HASH hardware accelerator
│   │   ├── can.rs                  # CAN driver
│   │   ├── qspi.rs                # QSPI driver for external NOR flash
│   │   └── time.rs                 # Hertz/Duration helpers
```

---

## 6. Build System

### 6.1 PAC Crate Generation (`hc32f460-pac`)

The PAC is generated from the official SVD using `svd2rust`. One-time generation steps:

```bash
# Install svd2rust and form (formatter)
cargo install svd2rust
cargo install form

# Optional: patch SVD first (fix descriptions, add missing info)
# python3 scripts/patch_svd.py svd/HDSC_HC32F460.svd svd/HDSC_HC32F460.patched.svd

# Generate PAC
cd hc32f460-pac
svd2rust -i svd/HDSC_HC32F460.svd --target cortex-m
form -i lib.rs -o src/
rm lib.rs
cargo fmt
```

The generated PAC provides typed register access for all 74 peripherals. Since the SVD has no `<interrupt>` definitions, we hand-write `device.x` with the 143 NVIC interrupt vectors (Int000–Int142) and expose interrupt source constants for INTC SEL mapping.

**PAC Cargo.toml**:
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

### 6.2 HAL Cargo.toml Key Dependencies

```toml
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
embedded-hal-1 = { package = "embedded-hal", version = "1.0" }
embedded-hal-async = "1.0"
embedded-hal-nb = "1.0"
embedded-io = "0.7"
embedded-io-async = "0.7"
embedded-storage = "0.3"
defmt = { version = "1.0", optional = true }
```

### 6.3 Cargo Features

```toml
[features]
default = ["rt"]
rt = []

# Chip selection (exactly one required)
hc32f460 = []
# hc32f4a0 = []  # future

# Time driver
time = ["dep:embassy-time", "embassy-embedded-hal/time"]
_time-driver = ["dep:embassy-time-driver", "time", "dep:embassy-time-queue-utils"]
time-driver-timera1 = ["_time-driver"]

# Logging
defmt = ["dep:defmt", "embassy-sync/defmt", "embassy-hal-internal/defmt"]

# PAC re-export
unstable-pac = []

# Boot mode
mcuboot = []  # Sets flash load offset = 0x8000
```

### 6.4 build.rs

Responsibilities:
1. Verify exactly one chip feature is enabled
2. Set `cfg` flags for available peripherals (e.g., `cfg(usart)`, `cfg(spi)`, `cfg(i2c)`)
3. Generate `memory.x` linker script with correct FLASH/RAM origin and size
4. Handle `mcuboot` feature: adjust FLASH origin by 0x8000, emit ICG section only when not using bootloader
5. Emit the `_generated.rs` file with interrupt vector table entries (matching `cortex-m-rt`)

### 6.5 Linker Script / Memory Layout

| Mode | FLASH Origin | FLASH Size | RAM Origin | RAM Size |
|---|---|---|---|---|
| **Standalone (HC32F460XE)** | 0x00000000 | 512 KB | 0x1FFF8000 | 192 KB |
| **MCUBoot slot0** | 0x00008000 | 224 KB (0x38000) | 0x1FFF8000 | 192 KB |
| **Standalone (HC32F460XC)** | 0x00000000 | 256 KB | 0x1FFF8000 | 192 KB |

ICG (Initial Configuration) section at offset 0x400: Only emitted in standalone mode (no bootloader). Contains watchdog, clock, and other hardware presets.

---

## 7. Init Sequence

`embassy_hdsc::init(config) -> Peripherals` performs:

1. **SRAM init**: Set wait cycles, enable cache (`LL_SRAM_SET_LATENCY`)
2. **Flash init**: Set read latency (5 for 200MHz), enable cache (`LL_EFM_SET_LATENCY`)
3. **Debug port**: Release unused JTAG pins (JTDO, TRST, JTDI)
4. **GPIO init**: Unlock, enable input-always-on, lock
5. **Clock init**: Configure HSE → MPLL → system clock, set bus prescalers, enable AOS
6. **INTC init**: Write SEL registers for used peripherals, configure VSSEL for shared vectors
7. **DMA init**: Enable FCG0 clock for DMA1/DMA2
8. **EXTI init**: Clear all pending flags
9. **Time driver init**: Configure TimerA, start counting
10. Return `Peripherals::take()`

---

## 8. Driver Implementation Priority

Phased plan prioritizing peripherals **required by the current application**.

| Phase | Drivers | Rationale |
|---|---|---|
| **Phase 1 — Minimal boot** | PAC (svd2rust), RCC, GPIO, Pinctrl, USART (blocking), INTC, linker script | Get `defmt`/RTT or UART println working; GPIO and pin-muxing are foundational |
| **Phase 2 — Async core** | USART (interrupt-async), time driver, EXTI, DMA | Enable async/await patterns; EXTI needed by app; DMA for I2S |
| **Phase 3 — App-required peripherals** | I2S (DMA-backed), Watchdog (WDT+SWDT), TRNG, CRC | **All required by current application**; I2S is audio path, WDT for reliability, TRNG for security, CRC for data integrity |
| **Phase 4 — Bus peripherals & storage** | SPI (blocking + DMA), I2C (blocking + interrupt), Flash, MCUBoot | Bus peripherals for EEPROM/NOR/sensors; OTA update path |
| **Phase 5 — Future (not currently needed)** | ADC, RTC, AES, HASH, CAN, QSPI, SDIO, USB, Timer0/4/6, CMP, DCU, EMB, FCM, KEYSCAN, WKTM | Deferred — implement on demand |

> **Note on UART**: DMA mode is excluded from all phases due to a known hardware bug. USART async uses interrupt-driven ring buffers only.

---

## 9. Testing

### 9.1 Test Project

Create `$project_root/embassy/examples/hc32f460/` with:
- `Cargo.toml` targeting `thumbv7em-none-eabi`
- Per-driver example binaries (e.g., `blinky.rs`, `uart_hello.rs`, `spi_flash.rs`, `i2c_eeprom.rs`)
- `.cargo/config.toml` with probe-rs runner config

### 9.2 MCUBoot Test Firmware

- Build with `mcuboot` feature (flash offset 0x8000)
- Verify boot from slot0 on `hc32f460_c1` board
- Test firmware upgrade via external SPI NOR flash (slot1 at EN25Q32 offset 0x0)

### 9.3 CI Checks

- `cargo build` for each chip feature
- `cargo clippy` + `cargo fmt`
- Host-side unit tests for clock calculation, baud rate computation, register bitfield logic

---

## 10. Key Differences from embassy-stm32

| Aspect | embassy-stm32 | embassy-hdsc |
|---|---|---|
| **PAC** | `stm32-metapac` (auto-generated, 1000+ chips) | `hc32f460-pac` (svd2rust from official SVD) |
| **Chip selection** | Feature per exact chip part number | Feature per chip family |
| **build.rs** | Reads metapac metadata, generates 2800 lines | Simple: memory.x + cfg flags |
| **Interrupt model** | Direct NVIC vectors per peripheral | INTC multiplexer: SEL + VSSEL mapping |
| **GPIO pull** | Pull-up + Pull-down | Pull-up only |
| **GPIO lock** | Not required | Must unlock/lock around register writes |
| **Clock gating** | RCC APB/AHB enable/reset | PWC FCG0–3 (bit-clear to enable, no reset) |
| **DMA trigger** | Direct peripheral→DMA request line | AOS event-source number mapping |

---

## 11. Open Questions

1. **HC32F4A0 support scope**: Port simultaneously or defer? (Recommend: defer, add later as second chip feature)
2. **Pinctrl type-safety**: Use type-state for pin alt-functions (compile-time valid pinmux) or runtime validation? (Recommend: type-state with `impl_pin!` macro, matching embassy-stm32)
3. **UART DMA bug**: The known DMA mode bug should be documented with specifics (which USART units, which DMA channels, under what conditions). If a future silicon revision fixes it, DMA mode can be added behind a feature flag.
4. **Embassy upstream contribution**: Target eventual merge into embassy monorepo or keep as separate crate? (Recommend: separate repo initially, upstream later)