# Static Peripheral Configuration Refactor Plan

## Goals

1. Make driver-level peripheral choices predefined for the `embassy-hdsc` crate: USART, SPI, I2C, and I2S pin assignment, clock rate, mode, DMA channel, IRQ priority, and enable/disable state live in a checked-in board TOML.
2. Move register-value calculation to `build.rs`: MCU-side driver initialization should enable clocks, configure generated pins, and write generated register constants without divider searches.

The first flash-size wins are removing target-side baud/divider calculations from USART/I2C/SPI/I2S while keeping the current application code stable during migration.

## Scope

Static config is intentionally limited to BSP/driver-level peripherals:

- USART
- SPI
- I2C
- I2S

Out of scope for this refactor:

- RCC setup. All current boards use the same RCC preset, so keep the existing hardcoded RCC implementation.
- Application GPIO such as scan LEDs, relays, buttons, and board-specific control pins. Their initialization is simple and should stay in the application for now.
- Application bring-up changes during phase 2.

## Current State

The HAL currently exposes flexible constructors:

- `usart::Uart::new(p.USARTx, tx, rx, Config { baudrate, ... }, irq_priority)`
- `i2c::I2c::new(p.I2Cx, sda, scl, Config { frequency_hz }, irq_priority)`
- `spi::Spi::{new,new_dma,new_interrupt}(p.SPIx, sck, mosi, miso, cs, ..., Config { frequency, mode, ... })`
- `i2s::I2s::new_tx_dma(p.I2Sx, pins..., dma, Config { sample_rate, ... })`

Those APIs stay available. With `static-config` enabled, the same APIs can use generated register constants for configured instances. Without `static-config`, the crate keeps the existing runtime calculation behavior.

## Chosen Config Format

Use a small TOML subset parsed by `build.rs`, with no extra build dependencies.

Default path:

```text
embassy/embassy-hdsc/boards/hc32f460-c1.toml
```

The application selects it through one of:

- `HDSC_BOARD_CONFIG=/absolute/or/relative/path.toml`
- The built-in default board file when the env var is absent
- Cargo feature aliases later, for example `board-hc32f460-c1`

## Example TOML Shape

Every peripheral instance has an `enabled` switch. Disabled instances are not emitted as active static configs, so boards can omit unused blocks such as the audio path.

```toml
[usart.USART1]
enabled = true
tx = "PA9"
rx = "PA10"
baud = 115_200
parity = "none"
stop_bits = 1
rx_irq_priority = 0x90

[spi.SPI1]
enabled = true
sck = "PA5"
mosi = "PA7"
miso = "PA6"
cs = "PA4"
mode = 0
bit_order = "msb"
frequency_hz = 50_000_000
backend = "dma"
tx_dma = "DMA2_CH2"
rx_dma = "DMA2_CH3"

[i2c.I2C1]
enabled = true
scl = "PC0"
sda = "PC1"
frequency_hz = 50_000
irq_priority = 0x90
bus_recovery = true

[i2s.I2S3]
enabled = false
mclk = "PB12"
ck = "PB13"
ws = "PB14"
sd = "PB15"
tx_dma = "DMA1_CH0"
standard = "philips"
data_length = 16
channel_length = 16
master_clock = true
sample_rate = 11_025
```

Clock input values used for divider generation stay in `build.rs` for this stage and must match the current RCC preset. RCC can become static later if boards diverge.

## Generated Output

`build.rs` parses the board TOML and generates:

```text
$OUT_DIR/hdsc_board_config.rs
```

Included by `src/lib.rs`:

```rust
#[cfg(feature = "static-config")]
pub mod board_config {
    include!(concat!(env!("OUT_DIR"), "/hdsc_board_config.rs"));
}
```

Generated code uses simple per-instance modules and constants so unused instances disappear under LTO:

```rust
pub mod spi1 {
    pub const ENABLED: bool = true;
    pub const SCK_PORT: u8 = 0;
    pub const SCK_PIN: u8 = 5;
    pub const SCK_PCR: u16 = 0x0000;
    pub const SCK_PFSR: u16 = 0x002B;
    pub const CFG1: u32 = 0x0000_0010;
    pub const CFG2: u32 = 0x0000_0400;
    pub const CR1_INIT: u32 = 0x0000_0008;
    pub const TX_DMA_CH: u8 = 6;
    pub const RX_DMA_CH: u8 = 7;
}
```

## HAL Support Needed

### GPIO

Add `configure_pin_raw(port, pin, pcr, pfsr)` for generated PCR/PFSR values. Keep `configure_pin(...)` for compatibility and for application-level GPIO.

### USART

Generate TX/RX raw pin configs, PR, BRR, CR1, CR2, CR3, and RX IRQ priority.

With `static-config` enabled:

- `Uart::new(...)` keeps its current signature.
- If the USART instance is enabled in the board TOML, initialize from generated constants.
- If the instance is absent/disabled, fall back to the current runtime calculation path.

### I2C

Generate SCL/SDA raw pin configs, CCR, FLTR, CR3, IRQ priority, and bus-recovery flag.

With `static-config` enabled:

- `I2c::new(...)` keeps its current signature.
- Configured instances write generated CCR/FLTR/CR3 values and skip `compute_ccr()`.
- Bus recovery is controlled by the generated `bus_recovery` flag.

### SPI

Generate SCK/MOSI/MISO raw pin configs, CFG1, CFG2, CR1 init value, DMA channel indexes, and AOS trigger sources.

With `static-config` enabled:

- `Spi::{new,new_dma,new_interrupt}(...)` keep their current signatures.
- Configured instances write generated CFG1/CFG2/CR1 and skip `compute_mbr()`.
- DMA trigger setup can use generated trigger constants for configured instances.

### I2S

Generate MCLK/CK/WS/SD raw pin configs, CKSEL, CFGR, PR, CTRL init value, DMA channel, and DMA trigger source.

With `static-config` enabled:

- `I2s::new_tx_dma(...)` keeps its current signature.
- Configured instances write generated CKSEL/CFGR/PR/CTRL values and skip `compute_clk_div()`.
- Disabled I2S blocks fall back to runtime API behavior only if called.

## Migration Phases

### Phase 1: Generate Constants Only

Status: complete.

- Add board TOML for USART/SPI/I2C/I2S only.
- Add `static-config` feature.
- Generate `board_config` constants from `build.rs`.
- Compare generated constants against a pyOCD register dump from the current firmware.
- Keep all driver and application behavior unchanged.

### Phase 2: Use Generated Values Inside `embassy-hdsc`

Status: complete.

- Update USART/SPI/I2C/I2S driver initialization to prefer generated values when `static-config` is enabled.
- Keep existing public APIs and current application call sites unchanged.
- Fall back to the existing runtime calculation path for disabled or unconfigured instances when `runtime-config` is enabled.
- Build and test after each driver family.
- Compare initialized registers against the saved pyOCD dump.

### Phase 3: Feature-Switch Extra Arguments

Status: complete.

- Keep the current constructor signatures.
- When `static-config` is enabled, ignore extra runtime arguments that duplicate board TOML values, such as pin choices, baud/frequency config, DMA channel selection, and IRQ priority.
- When `static-config` is disabled, those arguments keep their current behavior.
- Validation can be added later as debug-only assertions; release static builds currently avoid that runtime cost.

### Phase 4: Release Static-Only Build

Status: complete for the current `rshc` firmware.

- Add `runtime-config` as an explicit compatibility feature.
- Keep `runtime-config` in the `embassy-hdsc` default feature set so old users remain source-compatible when `static-config` is disabled.
- Gate target-side USART baud search, I2C CCR search, SPI MBR search, and I2S divider search behind `runtime-config`.
- Disable `runtime-config` in `rshc` by setting `default-features = false` on `embassy-hdsc` and enabling only `static-config` plus the required chip/time features.
- Keep application call sites unchanged for now; generated convenience constructors or a generated board-peripheral split can still be added later if we want to remove duplicate arguments from application code.

## Validation

Host-side validation in `build.rs`:

- Peripheral name is known.
- Peripheral block has `enabled`.
- Pin is legal for the selected peripheral signal and alternate function.
- DMA channel is legal for the configured backend.
- Generated baud/frequency error is within tolerance.
- Required RCC-derived clock constants match the current RCC preset.

Target-side validation:

- Build after each phase with `rshc/scripts/build.sh`.
- Compare generated constants and initialized registers against `rshc/config-register-dump.toml`.
- Flash hardware after each converted peripheral family.
- Record binary size after each phase.

## Decisions

- Keep the board TOML in `embassy-hdsc/boards` because it is BSP/driver-level configuration.
- Keep RCC hardcoded in this stage.
- Keep application GPIO out of static config.
- Phase 2 changes driver internals only; public API and `rshc` call sites stay stable.
- Favor direct generated register writes in static paths, but keep runtime paths intact until release firmware no longer needs them.
