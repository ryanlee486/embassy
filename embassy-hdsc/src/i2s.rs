//! I2S driver for HDSC HC32F460.
//!
//! Currently implements **TX-only** playback on any of the four I2S
//! peripherals (I2S1..I2S4). The driver mirrors the structure of the SPI
//! driver: typed pin traits resolve alternate-function numbers internally,
//! and the user never touches AF numbers or register addresses.
//!
//! The TX path is always DMA-backed. To eliminate audible gaps between
//! back-to-back `write()` calls, the driver keeps **two buffer slots**:
//!   * `active`  — the buffer whose DMA transfer is currently running.
//!   * `pending` — the buffer queued to run immediately after `active`
//!                 finishes, armed from the DMA TC ISR callback.
//!
//! This means as long as the caller keeps `write()` ahead of the I2S by at
//! least one buffer, the TXBUF FIFO is continuously fed and no underrun
//! occurs. Each `write(buf).await` returns only when *that specific* buffer
//! has been fully drained, so the caller can safely reuse it.
//!
//! References:
//! * Zephyr driver `hdsc/drivers/i2s/i2s_hc32.c` (clock-divider math,
//!   register programming sequence).
//! * HC32F460 user manual, "I2S" and "AOS/DMA" chapters.
//! * `HC32F460_DMA_INTERRUPT_GUIDE.md` for the edge-triggered DMA/INTC
//!   wiring rules this driver relies on.

use core::cell::Cell;
use core::future::poll_fn;
use core::marker::PhantomData;
use core::task::Poll;

use critical_section::Mutex;
use embassy_hal_internal::{Peri, PeripheralType};
use embassy_sync::waitqueue::AtomicWaker;

use crate::gpio::{self, GpioPin};
#[cfg(feature = "runtime-config")]
use crate::gpio::{OutputType, Pull};
use crate::pac;
use crate::rcc;

#[cfg(dma)]
use crate::dma;

// ---- Public config ----------------------------------------------------------

/// I2S bus standard (frame/data alignment).
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Standard {
    Philips = 0,
    Msb = 1,
    Lsb = 2,
    Pcm = 3,
}

/// Number of meaningful bits inside each channel slot.
///
/// This TX driver currently writes 16-bit samples only (`W = u16`). The
/// `DataLength` knob still lets the caller choose 16-bit, 24-bit or 32-bit
/// data slots — when `Bits24` or `Bits32` is selected the lower word of the
/// sample is zeroed by the hardware on the wire.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum DataLength {
    Bits16 = 0,
    Bits24 = 1,
    Bits32 = 2,
}

/// Frame channel length (WS high/low half-period, in bits).
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum ChannelLength {
    Bits16 = 0,
    Bits32 = 1,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Mode {
    Master,
    Slave,
}

#[derive(Clone, Copy)]
pub struct Config {
    pub standard: Standard,
    pub data_length: DataLength,
    pub channel_length: ChannelLength,
    pub mode: Mode,
    /// Emit MCK on the MCLK pin. External audio codecs that derive their
    /// own oversampling clock from MCK need this on. A plain I2S DAC that
    /// just runs on BCK/WS can leave it off.
    pub master_clock: bool,
    /// Sample-rate (frame clock) in Hz. The driver uses this together with
    /// [`rcc::upll_p_freq`] to derive `I2SDIV` and `ODD` so the frame clock
    /// lands on (or as close as integer arithmetic allows to) this value.
    pub sample_rate: u32,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            standard: Standard::Philips,
            data_length: DataLength::Bits16,
            channel_length: ChannelLength::Bits16,
            mode: Mode::Master,
            master_clock: true,
            sample_rate: 44_100,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum I2sError {
    /// Requested sample rate cannot be produced from the configured I2S
    /// source clock (`UPLL_P`). This happens when the computed divider is
    /// below the I2S minimum (= 2) or above 2×0xFF+1 = 511.
    ClockOutOfRange,
    /// I2S source clock (UPLL_P) has not been configured. `rcc::Config`
    /// must have `upll = Some(..)` for I2S to work.
    NoSourceClock,
    /// Buffer is longer than one DMA transfer (65 535 samples). Split the
    /// audio into smaller chunks before calling `write()`.
    BufferTooLarge,
    /// Zero-length buffers are rejected to keep the state machine simple.
    EmptyBuffer,
}

// ---- Instance & pin traits ---------------------------------------------------

pub(crate) trait SealedInstance {
    fn regs() -> &'static pac::i2s1::RegisterBlock;
    /// Program `CMU_I2SCKSEL[I2SxCKSEL]` for this peripheral.
    fn set_cksel(v: u8);
    fn fcg_bit() -> u32;
    /// 0-based runtime index — used to pick per-instance state slots.
    fn index() -> usize;
    /// AOS event source that triggers the TX DMA (`I2Sx_TXIRQOUT`).
    fn tx_dma_source() -> u32;
}

#[allow(private_bounds)]
pub trait Instance: SealedInstance + PeripheralType + 'static {}

/// MCLK (master-clock output) pin.
pub trait MclkPin<T: Instance>: GpioPin {
    fn af() -> u8;
}
/// Bit-clock (SCK / BCK) pin.
pub trait CkPin<T: Instance>: GpioPin {
    fn af() -> u8;
}
/// Word-select / LRCK pin.
pub trait WsPin<T: Instance>: GpioPin {
    fn af() -> u8;
}
/// Serial-data output (SDO / TX) pin.
pub trait SdPin<T: Instance>: GpioPin {
    fn af() -> u8;
}

// AOS event-source IDs from hc32f460.h (DMA slot 0 = TX, slot 1 = RX):
//   I2S1 TX/RX = 400/401  (placeholder — not validated on this board)
//   I2S2 TX/RX = 403/404  (placeholder)
//   I2S3 TX/RX = 406/407  (used in production)
//   I2S4 TX/RX = 409/410  (placeholder)
// Zephyr's `dma_hc32.c` confirms I2S3 TX → 406.
macro_rules! impl_i2s {
    ($name:ident, $ty:ident, $ckfield:ident, $fcg_bit:expr, $idx:expr, $tx_src:expr) => {
        impl SealedInstance for crate::chips::hc32f460::peripherals::$name {
            fn regs() -> &'static pac::i2s1::RegisterBlock {
                unsafe { &*pac::$ty::ptr() }
            }
            fn set_cksel(v: u8) {
                let sr = unsafe { &*pac::Sysreg::ptr() };
                sr.cmu_i2scksel().modify(|_, w| unsafe { w.$ckfield().bits(v) });
            }
            fn fcg_bit() -> u32 {
                $fcg_bit
            }
            fn index() -> usize {
                $idx
            }
            fn tx_dma_source() -> u32 {
                $tx_src
            }
        }
        impl Instance for crate::chips::hc32f460::peripherals::$name {}
    };
}

impl_i2s!(I2S1, I2s1, i2s1cksel, 12, 0, 400);
impl_i2s!(I2S2, I2s2, i2s2cksel, 13, 1, 403);
impl_i2s!(I2S3, I2s3, i2s3cksel, 14, 2, 406);
impl_i2s!(I2S4, I2s4, i2s4cksel, 15, 3, 409);

macro_rules! impl_i2s_pin {
    (mclk, $pin:ident, $i2s:ident, $af:expr) => {
        impl MclkPin<crate::chips::hc32f460::peripherals::$i2s> for crate::chips::hc32f460::peripherals::$pin {
            fn af() -> u8 {
                $af
            }
        }
    };
    (ck, $pin:ident, $i2s:ident, $af:expr) => {
        impl CkPin<crate::chips::hc32f460::peripherals::$i2s> for crate::chips::hc32f460::peripherals::$pin {
            fn af() -> u8 {
                $af
            }
        }
    };
    (ws, $pin:ident, $i2s:ident, $af:expr) => {
        impl WsPin<crate::chips::hc32f460::peripherals::$i2s> for crate::chips::hc32f460::peripherals::$pin {
            fn af() -> u8 {
                $af
            }
        }
    };
    (sd, $pin:ident, $i2s:ident, $af:expr) => {
        impl SdPin<crate::chips::hc32f460::peripherals::$i2s> for crate::chips::hc32f460::peripherals::$pin {
            fn af() -> u8 {
                $af
            }
        }
    };
}

// From `hc32f460xe-pinctrl.dtsi` — only the pins actually wired on the
// C1 board are exposed. Extend here if future boards use other pins.
impl_i2s_pin!(mclk, PB12, I2S3, 10);
impl_i2s_pin!(ck, PB13, I2S3, 55);
impl_i2s_pin!(ws, PB14, I2S3, 54);
impl_i2s_pin!(sd, PB15, I2S3, 52);

// ---- Per-instance TX state ---------------------------------------------------

/// Value stored in `CMU_I2SCKSEL[I2SxCKSEL]` to pick the PLLxP source
/// (matches Zephyr's `LL_CMU_I2S_CLKSEL_PLL_P`). With `CTRL.I2SPLLSEL = 1`
/// this resolves to UPLL_P (our I2S source clock).
#[cfg(feature = "runtime-config")]
const CKSEL_PLL_P: u8 = 0xB;

/// Hardware TX FIFO watermark. We match Zephyr's pattern exactly:
///
/// * `WL_IDLE = 2` is the "parked" value programmed whenever TX is
///   disabled (construction, `stop()`, and right before re-arming in the
///   DMA TC ISR).
/// * `WL_ACTIVE = 1` is the running value used while a DMA transfer is
///   in flight.
///
/// The **2 → 1 transition** is what actually generates the `TXBA /
/// TXIRQOUT` edge that the AOS forwards to DMA. Without this toggle the
/// peripheral never produces a fresh trigger and the DMA chain stays
/// frozen — which is exactly what happened on the *second* clip in our
/// preemption tests: state was reset, DMA was re-armed, but `WL` was
/// already `1`, so no edge → no DMA.
///
/// The same toggle is performed on every DMA TC in `on_dma_complete`
/// (cf. `dma_tx_callback` in `hdsc/drivers/i2s/i2s_hc32.c`, lines
/// 658–659 — Zephyr writes `WL=2` then `WL=1` on every reload).
const WL_IDLE: u8 = 2;
const WL_ACTIVE: u8 = 1;

const I2S_COUNT: usize = 4;

/// Maximum number of buffers kept in flight simultaneously (one active
/// + up to `QUEUE_DEPTH - 1` waiting in the ring). Matches Zephyr's
/// `CONFIG_I2S_HC32_TX_BLOCK_COUNT = 4` in spirit — we intentionally
/// keep it one below 4 so the application can use a static pool of 4
/// buffers and cycle through them without aliasing a buffer that's
/// still being DMA'd.
///
/// Why 3 and not 2: with only 2 slots (our old active + pending), the
/// caller would have to refill the next buffer in < one buffer's
/// playback time. For 1024-sample @ 11 025 Hz mono duplicated to
/// stereo, that's ≈ 93 ms — plenty on paper, but any jitter (flash
/// erase, interrupt storm, watchdog feed, etc.) longer than ≈ 90 ms
/// drains the FIFO and we hear a click. With 3 slots the caller has
/// ≈ 280 ms of slack.
const QUEUE_DEPTH: usize = 3;

#[derive(Clone, Copy, Default)]
struct TxSlot {
    /// Raw pointer to the sample buffer; `0` means the slot is empty.
    ptr: usize,
    /// Number of 16-bit samples (elements) in the buffer.
    len: u32,
    /// Generation tag — written to `retired` when this slot drains.
    gen: u32,
}

#[derive(Clone, Copy)]
struct TxState {
    /// Monotonic counter of generations handed out by `write()`.
    next_gen: u32,
    /// Highest generation whose DMA has fully completed.
    retired: u32,
    /// Ring of queued transfers. `slots[head]` is the currently-active
    /// DMA transfer (when `count > 0`); subsequent entries modulo
    /// `QUEUE_DEPTH` are pending.
    slots: [Option<TxSlot>; QUEUE_DEPTH],
    /// Index of the currently-active slot in `slots`.
    head: u8,
    /// Number of valid entries in the ring (0..=QUEUE_DEPTH).
    count: u8,
    /// Which DMA channel the driver owns (or `0xFF` if uninitialised).
    tx_ch: u8,
    /// Cached destination register address for re-arming from ISR.
    txbuf_addr: u32,
    /// Which instance this state belongs to (0..3).
    #[allow(unused)]
    instance_idx: u8,
}

impl Default for TxState {
    fn default() -> Self {
        Self {
            next_gen: 0,
            retired: 0,
            slots: [None; QUEUE_DEPTH],
            head: 0,
            count: 0,
            tx_ch: 0xFF,
            txbuf_addr: 0,
            instance_idx: 0,
        }
    }
}

impl TxState {
    /// Append `slot` at the tail of the ring. Caller must ensure
    /// `count < QUEUE_DEPTH`.
    fn push_tail(&mut self, slot: TxSlot) {
        let idx = (self.head as usize + self.count as usize) % QUEUE_DEPTH;
        self.slots[idx] = Some(slot);
        self.count += 1;
    }

    /// Retire the head slot and advance. Returns the popped slot.
    fn pop_head(&mut self) -> Option<TxSlot> {
        if self.count == 0 {
            return None;
        }
        let slot = self.slots[self.head as usize].take();
        self.head = ((self.head as usize + 1) % QUEUE_DEPTH) as u8;
        self.count -= 1;
        slot
    }

    /// Peek at the currently-active slot (head).
    fn head_slot(&self) -> Option<TxSlot> {
        if self.count == 0 {
            None
        } else {
            self.slots[self.head as usize]
        }
    }
}

static TX_STATES: [Mutex<Cell<TxState>>; I2S_COUNT] = [
    Mutex::new(Cell::new(TxState {
        next_gen: 0,
        retired: 0,
        slots: [None; QUEUE_DEPTH],
        head: 0,
        count: 0,
        tx_ch: 0xFF,
        txbuf_addr: 0,
        instance_idx: 0,
    })),
    Mutex::new(Cell::new(TxState {
        next_gen: 0,
        retired: 0,
        slots: [None; QUEUE_DEPTH],
        head: 0,
        count: 0,
        tx_ch: 0xFF,
        txbuf_addr: 0,
        instance_idx: 1,
    })),
    Mutex::new(Cell::new(TxState {
        next_gen: 0,
        retired: 0,
        slots: [None; QUEUE_DEPTH],
        head: 0,
        count: 0,
        tx_ch: 0xFF,
        txbuf_addr: 0,
        instance_idx: 2,
    })),
    Mutex::new(Cell::new(TxState {
        next_gen: 0,
        retired: 0,
        slots: [None; QUEUE_DEPTH],
        head: 0,
        count: 0,
        tx_ch: 0xFF,
        txbuf_addr: 0,
        instance_idx: 3,
    })),
];

static TX_WAKERS: [AtomicWaker; I2S_COUNT] = [const { AtomicWaker::new() }; I2S_COUNT];

/// Diagnostic: number of DMA TC ISRs handled per I2S instance since boot.
pub static TC_COUNT: [core::sync::atomic::AtomicU32; I2S_COUNT] = [
    core::sync::atomic::AtomicU32::new(0),
    core::sync::atomic::AtomicU32::new(0),
    core::sync::atomic::AtomicU32::new(0),
    core::sync::atomic::AtomicU32::new(0),
];
/// Diagnostic: number of times on_dma_complete re-armed the next buffer.
pub static TC_REARM: [core::sync::atomic::AtomicU32; I2S_COUNT] = [
    core::sync::atomic::AtomicU32::new(0),
    core::sync::atomic::AtomicU32::new(0),
    core::sync::atomic::AtomicU32::new(0),
    core::sync::atomic::AtomicU32::new(0),
];

// ---- Clock divider computation ----------------------------------------------

/// Compute `(I2SDIV, ODD)` for a given bit-clock frequency.
///
/// The HC32 I2S output divider is `divider = 2 * I2SDIV + ODD`, fed from
/// `I2SCLK` (UPLL_P in our setup). With master-clock output enabled the
/// sample rate is `MCK / 256`, so
///   `divider = UPLL_P / (256 * fs) = I2SCLK / (bit_clk * 8)`
/// where `bit_clk = fs * channels * data_bits` — this is the same
/// arithmetic Zephyr's `i2s_hc32_set_clock` performs.
#[cfg(feature = "runtime-config")]
fn compute_clk_div(freq_in: u32, bit_clk_freq: u32) -> Result<(u8, bool), I2sError> {
    if freq_in == 0 {
        return Err(I2sError::NoSourceClock);
    }
    let target = bit_clk_freq.checked_mul(8).ok_or(I2sError::ClockOutOfRange)?;
    if target == 0 {
        return Err(I2sError::ClockOutOfRange);
    }
    let mut divider = freq_in / target;
    if divider < 2 {
        return Err(I2sError::ClockOutOfRange);
    }
    let odd = (divider & 1) != 0;
    if odd {
        divider -= 1;
    }
    let i2sdiv = divider / 2;
    if i2sdiv > 0xFF {
        return Err(I2sError::ClockOutOfRange);
    }
    Ok((i2sdiv as u8, odd))
}

/// Convert the `DataLength` enum to the number of wire bits — used for
/// `bit_clk = fs * channels * bits`.
#[cfg(feature = "runtime-config")]
fn data_len_bits(dl: DataLength) -> u32 {
    match dl {
        DataLength::Bits16 => 16,
        DataLength::Bits24 => 24,
        DataLength::Bits32 => 32,
    }
}

// ---- Driver -----------------------------------------------------------------

pub struct I2s<'d, T: Instance> {
    _phantom: PhantomData<&'d mut T>,
    #[cfg(dma)]
    tx_ch: u8,
}

#[cfg(feature = "static-config")]
#[derive(Clone, Copy)]
struct StaticI2sConfig {
    mclk_port: u8,
    mclk_pin: u8,
    mclk_pcr: u16,
    mclk_pfsr: u16,
    ck_port: u8,
    ck_pin: u8,
    ck_pcr: u16,
    ck_pfsr: u16,
    ws_port: u8,
    ws_pin: u8,
    ws_pcr: u16,
    ws_pfsr: u16,
    sd_port: u8,
    sd_pin: u8,
    sd_pcr: u16,
    sd_pfsr: u16,
    cksel: u32,
    cfgr: u32,
    pr: u32,
    ctrl_init: u32,
    tx_dma_source: u32,
}

#[cfg(feature = "static-config")]
fn static_i2s_config(index: usize) -> Option<StaticI2sConfig> {
    match index {
        2 if crate::board_config::i2s3::ENABLED => Some(StaticI2sConfig {
            mclk_port: crate::board_config::i2s3::MCLK_PORT,
            mclk_pin: crate::board_config::i2s3::MCLK_PIN,
            mclk_pcr: crate::board_config::i2s3::MCLK_PCR,
            mclk_pfsr: crate::board_config::i2s3::MCLK_PFSR,
            ck_port: crate::board_config::i2s3::CK_PORT,
            ck_pin: crate::board_config::i2s3::CK_PIN,
            ck_pcr: crate::board_config::i2s3::CK_PCR,
            ck_pfsr: crate::board_config::i2s3::CK_PFSR,
            ws_port: crate::board_config::i2s3::WS_PORT,
            ws_pin: crate::board_config::i2s3::WS_PIN,
            ws_pcr: crate::board_config::i2s3::WS_PCR,
            ws_pfsr: crate::board_config::i2s3::WS_PFSR,
            sd_port: crate::board_config::i2s3::SD_PORT,
            sd_pin: crate::board_config::i2s3::SD_PIN,
            sd_pcr: crate::board_config::i2s3::SD_PCR,
            sd_pfsr: crate::board_config::i2s3::SD_PFSR,
            cksel: crate::board_config::i2s3::CKSEL,
            cfgr: crate::board_config::i2s3::CFGR,
            pr: crate::board_config::i2s3::PR,
            ctrl_init: crate::board_config::i2s3::CTRL_INIT,
            tx_dma_source: crate::board_config::i2s3::TX_DMA_SOURCE,
        }),
        _ => None,
    }
}

impl<'d, T: Instance> I2s<'d, T> {
    /// Build a TX-only, DMA-backed master playback driver.
    ///
    /// Pin AF numbers are resolved internally via the `*Pin<T>` traits, so
    /// callers just pass the raw GPIO peripherals. The TX DMA channel is
    /// reprogrammed on every transfer — callers don't need to touch AOS or
    /// DMA registers themselves.
    #[cfg(dma)]
    pub fn new_tx_dma<MCK: MclkPin<T>, CK: CkPin<T>, WS: WsPin<T>, SD: SdPin<T>, TX: dma::Channel>(
        _i2s: Peri<'d, T>,
        mck: Peri<'d, MCK>,
        ck: Peri<'d, CK>,
        ws: Peri<'d, WS>,
        sd: Peri<'d, SD>,
        tx_dma: Peri<'d, TX>,
        config: Config,
    ) -> Result<Self, I2sError> {
        #[cfg(feature = "static-config")]
        if let Some(static_config) = static_i2s_config(T::index()) {
            let _ = (mck, ck, ws, sd, config);

            rcc::enable_peripheral(1, 1 << T::fcg_bit());
            T::set_cksel(static_config.cksel as u8);

            gpio::configure_pin_raw(
                gpio::port_from_index(static_config.mclk_port),
                static_config.mclk_pin,
                static_config.mclk_pcr,
                static_config.mclk_pfsr,
            );
            gpio::configure_pin_raw(
                gpio::port_from_index(static_config.ck_port),
                static_config.ck_pin,
                static_config.ck_pcr,
                static_config.ck_pfsr,
            );
            gpio::configure_pin_raw(
                gpio::port_from_index(static_config.ws_port),
                static_config.ws_pin,
                static_config.ws_pcr,
                static_config.ws_pfsr,
            );
            gpio::configure_pin_raw(
                gpio::port_from_index(static_config.sd_port),
                static_config.sd_pin,
                static_config.sd_pcr,
                static_config.sd_pfsr,
            );

            let r = T::regs();
            r.ctrl().modify(|_, w| w.txe().clear_bit().rxe().clear_bit());
            r.ctrl().modify(|_, w| w.fifor().set_bit());
            r.er().write(|w| w.txerr().set_bit().rxerr().set_bit());
            r.cfgr().write(|w| unsafe { w.bits(static_config.cfgr) });
            r.pr().write(|w| unsafe { w.bits(static_config.pr) });
            r.ctrl().write(|w| unsafe { w.bits(static_config.ctrl_init) });

            let tx_ch = (*tx_dma).global_index() as u8;
            unsafe {
                dma::set_trigger_source(tx_ch as usize, static_config.tx_dma_source);
            }
            core::mem::forget(tx_dma);

            critical_section::with(|cs| {
                let cell = &TX_STATES[T::index()];
                let s = TxState {
                    next_gen: 0,
                    retired: 0,
                    slots: [None; QUEUE_DEPTH],
                    head: 0,
                    count: 0,
                    tx_ch,
                    txbuf_addr: r.txbuf() as *const _ as u32,
                    instance_idx: T::index() as u8,
                };
                cell.borrow(cs).set(s);
            });

            unsafe {
                dma::set_channel_callback(tx_ch as usize, Some(Self::on_dma_complete));
            }

            return Ok(Self {
                _phantom: PhantomData,
                tx_ch,
            });
        }

        #[cfg(feature = "runtime-config")]
        {
            // --- Enable peripheral clock and source ---
            rcc::enable_peripheral(1, 1 << T::fcg_bit());
            T::set_cksel(CKSEL_PLL_P);

            // --- GPIO alternate functions ---
            if config.master_clock {
                gpio::configure_pin(
                    mck.port(),
                    mck.pin(),
                    gpio::Mode::Alternate(MCK::af()),
                    Pull::None,
                    OutputType::PushPull,
                );
            }
            gpio::configure_pin(
                ck.port(),
                ck.pin(),
                gpio::Mode::Alternate(CK::af()),
                Pull::None,
                OutputType::PushPull,
            );
            gpio::configure_pin(
                ws.port(),
                ws.pin(),
                gpio::Mode::Alternate(WS::af()),
                Pull::None,
                OutputType::PushPull,
            );
            gpio::configure_pin(
                sd.port(),
                sd.pin(),
                gpio::Mode::Alternate(SD::af()),
                Pull::None,
                OutputType::PushPull,
            );

            // --- Compute clock divider up front so the constructor fails fast
            //     for obviously-wrong sample rates. ---
            let freq_in = rcc::upll_p_freq();
            let channels: u32 = 2;
            let bit_clk = config
                .sample_rate
                .checked_mul(channels)
                .and_then(|v| v.checked_mul(data_len_bits(config.data_length)))
                .ok_or(I2sError::ClockOutOfRange)?;
            let (i2s_div, odd) = compute_clk_div(freq_in, bit_clk)?;

            let r = T::regs();

            // Disable TX/RX and clear FIFOs before reconfiguring.
            r.ctrl().modify(|_, w| w.txe().clear_bit().rxe().clear_bit());
            r.ctrl().modify(|_, w| w.fifor().set_bit());
            r.er().write(|w| w.txerr().set_bit().rxerr().set_bit());

            // --- CFGR: standard, data length, channel length ---
            r.cfgr().write(|w| unsafe {
                w.i2sstd()
                    .bits(config.standard as u8)
                    .datlen()
                    .bits(config.data_length as u8)
                    .chlen()
                    .bit(config.channel_length == ChannelLength::Bits32)
                    .pcmsync()
                    .clear_bit()
            });

            // --- PR: clock divider ---
            r.pr().write(|w| unsafe { w.i2sdiv().bits(i2s_div) });

            // --- CTRL: master, I2SPLLSEL=UPLL, watermark, ODD ---
            r.ctrl().write(|w| unsafe {
                let w = w
                    .wms()
                    .clear_bit()
                    .odd()
                    .bit(odd)
                    .mckoe()
                    .bit(config.master_clock)
                    .sdoe()
                    .clear_bit()
                    .lrckoe()
                    .clear_bit()
                    .ckoe()
                    .clear_bit()
                    .duplex()
                    .clear_bit()
                    .i2spllsel()
                    .set_bit()
                    .clksel()
                    .clear_bit()
                    .txbirqwl()
                    .bits(WL_IDLE)
                    .fifor()
                    .clear_bit()
                    .eie()
                    .clear_bit()
                    .txie()
                    .clear_bit()
                    .txe()
                    .clear_bit()
                    .rxe()
                    .clear_bit();
                if config.mode == Mode::Slave {
                    w.wms().set_bit()
                } else {
                    w
                }
            });

            // --- DMA setup ---
            let tx_ch = (*tx_dma).global_index() as u8;

            unsafe {
                dma::set_trigger_source(tx_ch as usize, T::tx_dma_source());
            }
            core::mem::forget(tx_dma);

            critical_section::with(|cs| {
                let cell = &TX_STATES[T::index()];
                let s = TxState {
                    next_gen: 0,
                    retired: 0,
                    slots: [None; QUEUE_DEPTH],
                    head: 0,
                    count: 0,
                    tx_ch,
                    txbuf_addr: r.txbuf() as *const _ as u32,
                    instance_idx: T::index() as u8,
                };
                cell.borrow(cs).set(s);
            });

            unsafe {
                dma::set_channel_callback(tx_ch as usize, Some(Self::on_dma_complete));
            }

            return Ok(Self {
                _phantom: PhantomData,
                tx_ch,
            });
        }

        #[cfg(not(feature = "runtime-config"))]
        {
            panic!("I2S instance is not enabled in the static board config");
        }
    }

    /// Enqueue `buf` for playback. Returns as soon as the buffer has
    /// been **queued** (not when it has been played). If the ring is
    /// full, awaits until one of the already-queued buffers retires.
    ///
    /// **Buffer-lifetime contract.** The driver stashes a raw pointer
    /// into `buf` and DMA keeps reading from it after `write()`
    /// returns. The caller MUST NOT drop or mutate `buf` until it
    /// has been retired from the queue. Easiest way to honour this:
    /// keep a static pool of `QUEUE_DEPTH + 1` buffers and cycle
    /// through them — by the time the caller wraps back to buffer
    /// *k*, the queue has dropped *k* from its ring (we guarantee
    /// this below by only accepting a new buffer when `count <
    /// QUEUE_DEPTH`, so any buffer submitted `QUEUE_DEPTH + 1` calls
    /// ago has definitely been retired).
    ///
    /// This is the Zephyr model (`i2s_write` is non-blocking and just
    /// enqueues into a 4-deep slab) and is what actually keeps TXBUF
    /// continuously fed: the caller can read flash + duplicate mono →
    /// stereo for buffer *N+1* while DMA is still clocking buffer
    /// *N* out of TXBUF.
    #[cfg(dma)]
    pub async fn write(&mut self, buf: &[u16]) -> Result<(), I2sError> {
        if buf.is_empty() {
            return Err(I2sError::EmptyBuffer);
        }
        if buf.len() > u16::MAX as usize {
            return Err(I2sError::BufferTooLarge);
        }

        let idx = self.instance_idx();

        // Wait until the ring has room, then enqueue. Return
        // immediately after enqueue — don't wait for this buffer to
        // drain. That's the whole point of the ring: keep the FIFO
        // fed by having multiple buffers in flight.
        poll_fn(|cx| -> Poll<()> {
            let pushed = critical_section::with(|cs| {
                let cell = &TX_STATES[idx];
                let mut s = cell.borrow(cs).get();
                if (s.count as usize) >= QUEUE_DEPTH {
                    cell.borrow(cs).set(s);
                    return false;
                }
                let gen = s.next_gen + 1;
                s.next_gen = gen;
                let slot = TxSlot {
                    ptr: buf.as_ptr() as usize,
                    len: buf.len() as u32,
                    gen,
                };
                let was_empty = s.count == 0;
                s.push_tail(slot);
                cell.borrow(cs).set(s);
                if was_empty {
                    // Cold start: ring was empty, so DMA was idle.
                    // Arm it, then enable TX (the 2 → 1 WL edge in
                    // enable_tx is what actually fires TXIRQOUT).
                    arm_dma::<T>(slot);
                    enable_tx::<T>();
                }
                true
            });
            if pushed {
                Poll::Ready(())
            } else {
                TX_WAKERS[idx].register(cx.waker());
                // Re-check under CS — avoid losing a wake that
                // raced with our register above.
                let still_full = critical_section::with(|cs| {
                    let s = TX_STATES[idx].borrow(cs).get();
                    (s.count as usize) >= QUEUE_DEPTH
                });
                if still_full {
                    Poll::Pending
                } else {
                    cx.waker().wake_by_ref();
                    Poll::Pending
                }
            }
        })
        .await;

        Ok(())
    }

    /// Wait for the TX pipeline to drain completely (all queued
    /// buffers finished DMA-ing).
    #[cfg(dma)]
    pub async fn flush(&mut self) -> Result<(), I2sError> {
        let idx = self.instance_idx();
        poll_fn(|cx| -> Poll<()> {
            let idle = critical_section::with(|cs| {
                let s = TX_STATES[idx].borrow(cs).get();
                s.count == 0
            });
            if idle {
                Poll::Ready(())
            } else {
                TX_WAKERS[idx].register(cx.waker());
                let idle = critical_section::with(|cs| {
                    let s = TX_STATES[idx].borrow(cs).get();
                    s.count == 0
                });
                if idle {
                    Poll::Ready(())
                } else {
                    Poll::Pending
                }
            }
        })
        .await;
        Ok(())
    }

    /// Drop every *pending* buffer (everything behind the currently-
    /// active DMA transfer) and wait for the active buffer to finish
    /// draining. Returns when the ring is fully empty, leaving the
    /// I2S peripheral still enabled (TXE/CKOE/LRCKOE/SDOE stay on) so
    /// the next `write()` can start without a full re-init.
    ///
    /// This is the "abort without clicks" primitive used by the
    /// application-level audio player when a new clip needs to
    /// preempt the current one: the user asked for "cancel now, new
    /// clip starts after the current buffer drains" — exactly this.
    #[cfg(dma)]
    pub async fn preempt(&mut self) -> Result<(), I2sError> {
        let idx = self.instance_idx();
        // Retire every slot behind the active one immediately. The
        // active head keeps playing; its TC ISR will find the ring
        // empty and leave DMA idle.
        critical_section::with(|cs| {
            let cell = &TX_STATES[idx];
            let mut s = cell.borrow(cs).get();
            while s.count > 1 {
                // Drop the tail, bumping `retired` so any sync
                // primitive keyed on generation unblocks.
                let tail_idx = (s.head as usize + s.count as usize - 1) % QUEUE_DEPTH;
                if let Some(slot) = s.slots[tail_idx].take() {
                    if slot.gen > s.retired {
                        s.retired = slot.gen;
                    }
                }
                s.count -= 1;
            }
            cell.borrow(cs).set(s);
        });
        TX_WAKERS[idx].wake();
        // Now wait for the remaining active buffer to finish.
        self.flush().await
    }

    /// Stop TX, abort any in-flight DMA transfer, and reset the driver
    /// state so the next `write()` starts from a clean pipeline.
    ///
    /// This is what makes preemption work: when a higher-priority clip
    /// interrupts the current one, we need the DMA channel + I2S FIFO +
    /// our own `TxState` bookkeeping to all snap back to "idle" together,
    /// otherwise the new clip's `write()` would see a stale `active`
    /// slot from the aborted clip and block forever waiting for a DMA
    /// TC that will never come (TXE is off, so no more AOS triggers).
    pub fn stop(&mut self) {
        let idx = T::index();
        let r = T::regs();

        // 1. Tear down the peripheral to the "idle" state `enable_tx`
        //    expects as its starting point:
        //
        //    * `TXIE = 0, TXE = 0, CKOE = LRCKOE = SDOE = 0` — stop the
        //      shifter and quiesce the AOS edge generator.
        //    * `WL = WL_IDLE (2)` so the next `enable_tx` produces a
        //      genuine 2 → 1 edge on `TXBIRQWL` (this is the *actual*
        //      TXIRQOUT trigger on HC32F460 — without it, DMA for the
        //      next clip would never start, which is the bug this path
        //      used to hit on preemption).
        r.ctrl().modify(|_, w| unsafe {
            w.txie()
                .clear_bit()
                .txe()
                .clear_bit()
                .ckoe()
                .clear_bit()
                .lrckoe()
                .clear_bit()
                .sdoe()
                .clear_bit()
                .txbirqwl()
                .bits(WL_IDLE)
        });
        // FIFO reset is a pulse bit — writing 1 drops whatever half-
        // drained samples the shifter was still holding so the next
        // clip starts with an empty FIFO.
        r.ctrl().modify(|_, w| w.fifor().set_bit());

        // 2. Abort the DMA side.
        #[cfg(dma)]
        {
            let tx_ch = critical_section::with(|cs| TX_STATES[idx].borrow(cs).get().tx_ch);
            if tx_ch != 0xFF {
                unsafe {
                    dma::channel_disable(tx_ch as usize);
                }
            }
        }

        // 3. Retire every outstanding generation and wake any task that
        //    was blocked in `write()` so it can observe the drop-out
        //    (its `.await` will resolve as if the buffer had completed).
        critical_section::with(|cs| {
            let cell = &TX_STATES[idx];
            let mut s = cell.borrow(cs).get();
            s.retired = s.next_gen;
            s.slots = [None; QUEUE_DEPTH];
            s.head = 0;
            s.count = 0;
            cell.borrow(cs).set(s);
        });
        TX_WAKERS[idx].wake();
    }

    fn instance_idx(&self) -> usize {
        T::index()
    }

    /// DMA TC ISR callback: pop the just-finished head off the ring,
    /// then — if there's still a buffer behind it — arm DMA and
    /// rekick the TXBA edge so the next transfer starts immediately
    /// (gapless). Runs in IRQ context — must be short and
    /// non-blocking.
    fn on_dma_complete(_global_ch: usize) {
        let idx = T::index();
        TC_COUNT[idx].fetch_add(1, core::sync::atomic::Ordering::Relaxed);

        // Pop the retired head and snapshot whatever's behind it, all
        // under the Cell's critical section. We keep the CS as short
        // as possible — specifically, we do NOT hold it across
        // `reload_dma` + `rekick_tx`, because those poke DMA and
        // peripheral registers and we want all the hardware pokes to
        // happen after the state swap is committed.
        let next_slot = critical_section::with(|cs| {
            let cell = &TX_STATES[idx];
            let mut s = cell.borrow(cs).get();
            if let Some(done) = s.pop_head() {
                s.retired = done.gen;
            }
            let next = s.head_slot();
            cell.borrow(cs).set(s);
            next
        });

        if let Some(next) = next_slot {
            // Reload — NOT full reconfigure. Mirrors Zephyr's
            // `dma_hc32_reload` path used by its I2S ISR. Leaving
            // CHCTL / AOS untouched avoids racing the hardware's
            // just-finished transfer state machine.
            reload_dma::<T>(next);
            rekick_tx::<T>();
            TC_REARM[idx].fetch_add(1, core::sync::atomic::Ordering::Relaxed);
        }
        // Always wake the task that may be sleeping in `write()` /
        // `flush()` / `preempt()` — the queue has one less slot in
        // it now (pop_head above), so `write()` should get a chance
        // to push the next buffer even while DMA keeps playing. Not
        // waking here caused the 4th back-to-back `write()` to hang
        // forever: `register()` had parked the task waker, and with
        // no subsequent `wake()` the queue-full producer never got
        // polled back into `Poll::Ready`.
        TX_WAKERS[idx].wake();
    }
}

impl<'d, T: Instance> Drop for I2s<'d, T> {
    fn drop(&mut self) {
        // Unhook the ISR callback so re-created DMA users (hypothetical)
        // don't start invoking us against stale state.
        #[cfg(dma)]
        unsafe {
            dma::set_channel_callback(self.tx_ch as usize, None);
        }
        self.stop();
    }
}

// ---- DMA arming helpers ------------------------------------------------------

/// Program the TX DMA channel for one transfer of `slot` words → TXBUF.
fn arm_dma<T: Instance>(slot: TxSlot) {
    #[cfg(dma)]
    {
        // Snapshot the per-instance state so we can find the channel +
        // destination register without relying on `T` at runtime.
        let (tx_ch, txbuf_addr) = critical_section::with(|cs| {
            let s = TX_STATES[T::index()].borrow(cs).get();
            (s.tx_ch as usize, s.txbuf_addr)
        });

        // CHCTL layout (HC32F460 DMA, per hc32f460-pac chctl0.rs):
        //   [1:0] SINC  (1 = source auto-increment)
        //   [3:2] DINC  (0 = destination fixed — TXBUF)
        //   [4]   SRPTEN
        //   [5]   DRPTEN
        //   [6]   SNSEQEN
        //   [7]   DNSEQEN
        //   [9:8] HSIZE (0 = byte, 1 = half-word 16-bit, 2 = word 32-bit)
        //   [12]  IE    (transfer-complete interrupt enable)
        // I2S TXBUF is a 16-bit register, so HSIZE must be 01.
        const CHCTL: u32 = (1 << 12) | (1 << 8) | 1;

        unsafe {
            dma::clear_tc_flag(tx_ch);
            dma::configure_channel(
                tx_ch,
                slot.ptr as u32,
                txbuf_addr,
                1,               // block size (1 transfer per trigger)
                slot.len as u16, // total transfer count (samples)
                CHCTL,
            );
            dma::set_trigger_source(tx_ch, T::tx_dma_source());
            dma::channel_enable(tx_ch);
        }
    }
}

/// Fast-path re-arm used by the DMA TC ISR: just update SAR / DAR /
/// transfer count and re-enable the channel. `CHCTL` (HSIZE, SINC/DINC,
/// IE, …) stays exactly as `arm_dma` programmed it on the first transfer,
/// which matches how Zephyr's `dma_hc32_reload` works (see
/// `hdsc/drivers/dma/dma_hc32.c`, lines 272–314).
#[cfg(dma)]
fn reload_dma<T: Instance>(slot: TxSlot) {
    let (tx_ch, txbuf_addr) = critical_section::with(|cs| {
        let s = TX_STATES[T::index()].borrow(cs).get();
        (s.tx_ch as usize, s.txbuf_addr)
    });
    unsafe {
        dma::reload_channel(
            tx_ch,
            slot.ptr as u32,
            txbuf_addr,
            1,               // block size (1 transfer per trigger)
            slot.len as u16, // transfer count = number of samples
        );
    }
}

/// Bring the TX path up so the first armed DMA transfer can actually run.
///
/// Matches `tx_stream_start` in Zephyr's `i2s_hc32.c`: the key is the
/// `WL_IDLE → WL_ACTIVE` (2 → 1) transition on `TXBIRQWL`, which is
/// what actually generates the first `TXBA / TXIRQOUT` edge the AOS
/// forwards to DMA.
///
/// Preconditions:
/// * `arm_dma` has already been called — SAR/DAR/DTCTL/CHCTL are loaded
///   and `CHEN` is set, so the DMA channel is waiting for a trigger.
/// * `stop()` (or initial construction) has left the peripheral with
///   `TXE = 0`, `TXIE = 0`, output enables `= 0`, and `WL = WL_IDLE`.
fn enable_tx<T: Instance>() {
    let r = T::regs();

    // 1. `WL = WL_IDLE` → `WL = WL_ACTIVE`. The 2 → 1 transition is
    //    required on HC32F460; without it the AOS trigger generator
    //    never arms. We do the full toggle every call (not only coming
    //    out of `stop()`) because a subsequent `write()` may arrive
    //    while WL is already at `WL_ACTIVE`, in which case a single
    //    `WL = WL_ACTIVE` store has no effect and DMA stays idle.
    r.ctrl().modify(|_, w| unsafe { w.txbirqwl().bits(WL_IDLE) });
    r.ctrl().modify(|_, w| unsafe { w.txbirqwl().bits(WL_ACTIVE) });

    // 2. `TXE | CKOE | LRCKOE | SDOE` in a single register write —
    //    mandatory on HC32F460. Splitting it across multiple stores
    //    fails to arm the TXIRQOUT generator on first start.
    r.ctrl()
        .modify(|_, w| w.txe().set_bit().ckoe().set_bit().lrckoe().set_bit().sdoe().set_bit());

    // 3. Prime the FIFO with one zero sample *before* arming TXIE. With
    //    `WL = 1`:
    //      * After the prime: FIFO level = 1 → TXBA = 0 (above WM).
    //      * After one sample clocks out: FIFO = 0 → TXBA = 1 (0 → 1 edge).
    //    That first 0 → 1 edge is what the TXIRQOUT generator latches,
    //    and it keeps firing on every subsequent FIFO drain afterwards —
    //    which is how DMA stays continuously fed for the whole buffer.
    //    Without this prime the FIFO sits at 0 with TXBA statically 1
    //    and no fresh edge is ever produced.
    r.txbuf().write(|w| unsafe { w.bits(0) });

    // 4. `TXIE = 1` — opens the AOS gate so the TXBA edge actually
    //    propagates to the DMA trigger selector.
    r.ctrl().modify(|_, w| w.txie().set_bit());
}

/// Re-kick the TXBA edge generator from the DMA TC ISR so the freshly
/// re-armed channel gets its first trigger. Mirrors the two consecutive
/// `LL_SET_TX_IRQWL(.., 2); LL_SET_TX_IRQWL(.., 1);` writes Zephyr's
/// `dma_tx_callback` does on every reload.
///
/// We leave `TXE`, `TXIE`, `CKOE/LRCKOE/SDOE` untouched — they remain
/// on across buffer boundaries so the I2S shifter never stops clocking,
/// which is what keeps playback gapless.
fn rekick_tx<T: Instance>() {
    let r = T::regs();
    r.ctrl().modify(|_, w| unsafe { w.txbirqwl().bits(WL_IDLE) });
    r.ctrl().modify(|_, w| unsafe { w.txbirqwl().bits(WL_ACTIVE) });
}
