//! INTC event source IDs for the HC32F460.
//!
//! These constants are written to INTC SEL registers (`INTC.SELn`) to route
//! peripheral events to NVIC interrupt lines 0-127. Lines 128-142 use the
//! shared VSSEL mechanism instead.
//!
//! Values extracted from the Zephyr DTS (`hdsc/dts/arm/hdsc/f4/hc32f460.dtsi`)
//! and the HC32F460 reference manual event source table.

#![allow(missing_docs)]

// ---- External pin interrupts (EIRQ) ----
pub const EIRQ0: u32 = 0;
pub const EIRQ1: u32 = 1;
pub const EIRQ2: u32 = 2;
pub const EIRQ3: u32 = 3;
pub const EIRQ4: u32 = 4;
pub const EIRQ5: u32 = 5;
pub const EIRQ6: u32 = 6;
pub const EIRQ7: u32 = 7;
pub const EIRQ8: u32 = 8;
pub const EIRQ9: u32 = 9;
pub const EIRQ10: u32 = 10;
pub const EIRQ11: u32 = 11;
pub const EIRQ12: u32 = 12;
pub const EIRQ13: u32 = 13;
pub const EIRQ14: u32 = 14;
pub const EIRQ15: u32 = 15;

// ---- DMA1 ----
pub const DMA1_TC0: u32 = 32;
pub const DMA1_TC1: u32 = 33;
pub const DMA1_TC2: u32 = 34;
pub const DMA1_TC3: u32 = 35;
pub const DMA1_BTC0: u32 = 40;
pub const DMA1_BTC1: u32 = 41;
pub const DMA1_BTC2: u32 = 42;
pub const DMA1_BTC3: u32 = 43;
pub const DMA1_ERR: u32 = 48;

// ---- DMA2 ----
pub const DMA2_TC0: u32 = 36;
pub const DMA2_TC1: u32 = 37;
pub const DMA2_TC2: u32 = 38;
pub const DMA2_TC3: u32 = 39;
pub const DMA2_BTC0: u32 = 44;
pub const DMA2_BTC1: u32 = 45;
pub const DMA2_BTC2: u32 = 46;
pub const DMA2_BTC3: u32 = 47;
pub const DMA2_ERR: u32 = 49;

// ---- SWDT (Special Watchdog) ----
pub const SWDT_REFUDF: u32 = 87;

// ---- Timer A (TMRA) ----
pub const TMRA1_OVF: u32 = 256;
pub const TMRA1_UDF: u32 = 257;
pub const TMRA1_CMP: u32 = 258;
pub const TMRA2_OVF: u32 = 259;
pub const TMRA2_UDF: u32 = 260;
pub const TMRA2_CMP: u32 = 261;
pub const TMRA3_OVF: u32 = 262;
pub const TMRA3_UDF: u32 = 263;
pub const TMRA3_CMP: u32 = 264;
pub const TMRA4_OVF: u32 = 265;
pub const TMRA4_UDF: u32 = 266;
pub const TMRA4_CMP: u32 = 267;
pub const TMRA5_OVF: u32 = 268;
pub const TMRA5_UDF: u32 = 269;
pub const TMRA5_CMP: u32 = 270;
pub const TMRA6_OVF: u32 = 271;
pub const TMRA6_UDF: u32 = 272;
pub const TMRA6_CMP: u32 = 273;

// ---- USART1 ----
pub const USART1_EI: u32 = 278;
pub const USART1_RI: u32 = 279;
pub const USART1_TI: u32 = 280;
pub const USART1_TCI: u32 = 281;

// ---- USART2 ----
pub const USART2_EI: u32 = 283;
pub const USART2_RI: u32 = 284;
pub const USART2_TI: u32 = 285;
pub const USART2_TCI: u32 = 286;

// ---- USART3 ----
pub const USART3_EI: u32 = 288;
pub const USART3_RI: u32 = 289;
pub const USART3_TI: u32 = 290;
pub const USART3_TCI: u32 = 291;

// ---- USART4 ----
pub const USART4_EI: u32 = 293;
pub const USART4_RI: u32 = 294;
pub const USART4_TI: u32 = 295;
pub const USART4_TCI: u32 = 296;

// ---- SPI1 ----
pub const SPI1_SPEI: u32 = 299;
pub const SPI1_SPTXI: u32 = 300;
pub const SPI1_SPRXI: u32 = 301;
pub const SPI1_SPII: u32 = 302;

// ---- SPI3 ----
pub const SPI3_SPEI: u32 = 309;
pub const SPI3_SPTXI: u32 = 310;
pub const SPI3_SPRXI: u32 = 311;
pub const SPI3_SPII: u32 = 312;

// ---- I2S3 ----
pub const I2S3_TXIRQOUT: u32 = 408;

// ---- I2C1 ----
pub const I2C1_RXI: u32 = 420;
pub const I2C1_TXI: u32 = 421;
pub const I2C1_TEI: u32 = 422;
pub const I2C1_EEI: u32 = 423;

// ---- I2C3 ----
pub const I2C3_RXI: u32 = 428;
pub const I2C3_TXI: u32 = 429;
pub const I2C3_TEI: u32 = 430;
pub const I2C3_EEI: u32 = 431;

// ---- WDT (Watchdog) ----
pub const WDT_REFUDF: u32 = 439;

// ---- TRNG (True RNG) ----
pub const TRNG_END: u32 = 456;
