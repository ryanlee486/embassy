use core::cell::RefCell;
use core::future::poll_fn;
use core::ptr::addr_of_mut;
use core::task::Poll;

use critical_section::Mutex;
use embassy_sync::waitqueue::AtomicWaker;

use super::regs_from_base;

// ---------------------------------------------------------------------------
// RX ring-buffer sizing — per-USART
// ---------------------------------------------------------------------------
//
// Each USART gets its own RX ring buffer whose capacity is chosen for the
// traffic that peripheral actually carries.  Keeping them separate avoids
// paying a worst-case price on every UART.
//
// | Index | USART  | Cap    | Rationale                                        |
// |-------|--------|--------|--------------------------------------------------|
// | 0     | USART1 |   256  | Logger — sync writes only, no async reader.     |
// | 1     | USART2 |  6144  | AT modem (A1602/A1606).  OTA / log-upload MQTT   |
// |       |        |        | payloads are ~4 KiB raw ≈ 5.5 KiB base64 once   |
// |       |        |        | wrapped in the +CMQTTRECV envelope; 6 KiB gives  |
// |       |        |        | us a safety margin.  Matches the production     |
// |       |        |        | Zephyr driver's AT_UART_RX_BUFFER_SIZE.         |
// | 2     | USART3 |   256  | Currently unused.                                |
// | 3     | USART4 |   256  | Meter (BL0910) — 4-byte response bursts.        |
//
// If a new user needs a different size, change the constant below and the
// corresponding static storage; the rest of the driver adapts automatically.
const RX_CAP_USART1: usize = 256;
const RX_CAP_USART2: usize = 6 * 1024;
const RX_CAP_USART3: usize = 256;
const RX_CAP_USART4: usize = 256;

static mut RX_STORAGE_1: [u8; RX_CAP_USART1] = [0; RX_CAP_USART1];
static mut RX_STORAGE_2: [u8; RX_CAP_USART2] = [0; RX_CAP_USART2];
static mut RX_STORAGE_3: [u8; RX_CAP_USART3] = [0; RX_CAP_USART3];
static mut RX_STORAGE_4: [u8; RX_CAP_USART4] = [0; RX_CAP_USART4];

#[inline]
fn rx_cap(index: usize) -> usize {
    match index {
        0 => RX_CAP_USART1,
        1 => RX_CAP_USART2,
        2 => RX_CAP_USART3,
        3 => RX_CAP_USART4,
        _ => 0,
    }
}

#[inline]
fn rx_buf_ptr(index: usize) -> *mut u8 {
    // `addr_of_mut!` avoids creating an aliasing `&mut` to the static.
    // The pointer is only dereferenced inside `critical_section::with`,
    // so there is at most one accessor at a time.
    match index {
        0 => addr_of_mut!(RX_STORAGE_1) as *mut u8,
        1 => addr_of_mut!(RX_STORAGE_2) as *mut u8,
        2 => addr_of_mut!(RX_STORAGE_3) as *mut u8,
        3 => addr_of_mut!(RX_STORAGE_4) as *mut u8,
        _ => core::ptr::null_mut(),
    }
}

// ---------------------------------------------------------------------------
// TX ring-buffer sizing
// ---------------------------------------------------------------------------
//
// The TX interrupt path (`write`, `write_blocking` below) is kept available
// for future use, but in practice every caller today uses `Uart::blocking_
// write` (polling TX).  That matches the production Zephyr AT driver which
// also uses `uart_poll_out` on a per-byte loop — see
// `zrust/rust-wrapper/system/ringbuf_uart.c:rb_uart_send`.  A 256-byte TX
// ring is therefore more than enough for any residual users.
const TX_BUF_SIZE: usize = 256;

struct TxRing {
    buf: [u8; TX_BUF_SIZE],
    head: usize,
    tail: usize,
}

impl TxRing {
    const fn new() -> Self {
        Self {
            buf: [0; TX_BUF_SIZE],
            head: 0,
            tail: 0,
        }
    }
    fn is_empty(&self) -> bool {
        self.head == self.tail
    }
    fn is_full(&self) -> bool {
        ((self.tail + 1) % TX_BUF_SIZE) == self.head
    }
    fn push(&mut self, b: u8) -> bool {
        if self.is_full() {
            return false;
        }
        self.buf[self.tail] = b;
        self.tail = (self.tail + 1) % TX_BUF_SIZE;
        true
    }
    fn pop(&mut self) -> Option<u8> {
        if self.is_empty() {
            return None;
        }
        let b = self.buf[self.head];
        self.head = (self.head + 1) % TX_BUF_SIZE;
        Some(b)
    }
    fn available_write(&self) -> usize {
        if self.tail >= self.head {
            TX_BUF_SIZE - 1 - (self.tail - self.head)
        } else {
            self.head - self.tail - 1
        }
    }
}

pub(crate) struct State {
    rx_head: usize,
    rx_tail: usize,
    tx_buf: TxRing,
}

impl State {
    const fn new() -> Self {
        Self {
            rx_head: 0,
            rx_tail: 0,
            tx_buf: TxRing::new(),
        }
    }
}

/// Per-USART buffered state (4 instances max).
pub(crate) static STATES: [Mutex<RefCell<State>>; 4] = [
    Mutex::new(RefCell::new(State::new())),
    Mutex::new(RefCell::new(State::new())),
    Mutex::new(RefCell::new(State::new())),
    Mutex::new(RefCell::new(State::new())),
];

static RX_WAKERS: [AtomicWaker; 4] = [const { AtomicWaker::new() }; 4];

/// Number of times the RXNE/error ISR has fired per UART. Used by the
/// AT-modem driver to verify the ISR is re-arming and not stalling
/// behind a latched ORE flag during long modem responses.
static RX_IRQ_COUNT: [core::sync::atomic::AtomicU32; 4] = [const { core::sync::atomic::AtomicU32::new(0) }; 4];

/// Total number of RX bytes pushed into the ring per UART.
static RX_BYTE_COUNT: [core::sync::atomic::AtomicU32; 4] = [const { core::sync::atomic::AtomicU32::new(0) }; 4];

/// Total number of ORE error latches observed per UART.
static RX_ORE_COUNT: [core::sync::atomic::AtomicU32; 4] = [const { core::sync::atomic::AtomicU32::new(0) }; 4];

/// Microsecond timestamp (from `Instant::now`, truncated to `u32`) of
/// the most recent RX ISR that actually pushed a byte into the ring.
/// Cortex-M4 has no 64-bit atomics so we keep the low 32 bits, which
/// wrap every ~71 minutes — plenty for "how long since the last byte
/// right now" diagnostics. A stored value of `0` means "no byte ever
/// received" (race-free because we also store a sentinel when we
/// first see data below).
static RX_LAST_BYTE_US: [core::sync::atomic::AtomicU32; 4] = [const { core::sync::atomic::AtomicU32::new(0) }; 4];

/// Longest observed gap (in µs, also truncated to u32) between two
/// consecutive RX bytes, per UART. On a healthy 115200-baud channel
/// this should sit well under 1000 µs during an active modem
/// response. Resettable via [`rx_reset_max_gap`].
static RX_MAX_GAP_US: [core::sync::atomic::AtomicU32; 4] = [const { core::sync::atomic::AtomicU32::new(0) }; 4];

/// Snapshot of `(irq_count, byte_count, ore_count)` for diagnostics.
pub fn rx_stats(index: usize) -> (u32, u32, u32) {
    use core::sync::atomic::Ordering::Relaxed;
    (
        RX_IRQ_COUNT[index].load(Relaxed),
        RX_BYTE_COUNT[index].load(Relaxed),
        RX_ORE_COUNT[index].load(Relaxed),
    )
}

/// Micros since the last successful RX byte on this UART. Returns
/// `u32::MAX` if no byte has ever been received. Wraps roughly every
/// 71 minutes (the micros counter is truncated to 32 bits) but the
/// wrap only matters if a command idles for that long, which never
/// happens in the AT protocol.
pub fn rx_since_last_byte_us(index: usize) -> u32 {
    use core::sync::atomic::Ordering::Relaxed;
    let last = RX_LAST_BYTE_US[index].load(Relaxed);
    if last == 0 {
        return u32::MAX;
    }
    let now = embassy_time::Instant::now().as_micros() as u32;
    now.wrapping_sub(last)
}

/// Largest inter-byte gap (µs) observed on this UART since the last
/// call to [`rx_reset_max_gap`]. Purely informational.
pub fn rx_max_gap_us(index: usize) -> u32 {
    use core::sync::atomic::Ordering::Relaxed;
    RX_MAX_GAP_US[index].load(Relaxed)
}

/// Reset the recorded max-gap back to 0 so the next measurement window
/// starts fresh.
pub fn rx_reset_max_gap(index: usize) {
    use core::sync::atomic::Ordering::Relaxed;
    RX_MAX_GAP_US[index].store(0, Relaxed);
}
static TX_WAKERS: [AtomicWaker; 4] = [const { AtomicWaker::new() }; 4];

// ---------------------------------------------------------------------------
// RX ring helpers — pointer-based because the backing storage lives in
// a separate `static mut` sized per-UART.
// ---------------------------------------------------------------------------
#[inline]
fn rx_is_empty(state: &State) -> bool {
    state.rx_head == state.rx_tail
}

#[inline]
fn rx_len(index: usize, state: &State) -> usize {
    let cap = rx_cap(index);
    if state.rx_tail >= state.rx_head {
        state.rx_tail - state.rx_head
    } else {
        cap - state.rx_head + state.rx_tail
    }
}

fn rx_push(index: usize, state: &mut State, byte: u8) -> bool {
    let cap = rx_cap(index);
    let next = (state.rx_tail + 1) % cap;
    if next == state.rx_head {
        // Full — oldest data wins (drop the new byte).  AT protocol
        // errors are caught by per-command timeouts, so silently
        // dropping on overflow is preferable to corrupting head/tail.
        return false;
    }
    // SAFETY: rx_buf_ptr(index) is a valid pointer to RX_STORAGE_n of
    // length `cap`; rx_tail < cap is maintained as an invariant; we are
    // inside a critical section so no other accessor can race.
    unsafe {
        *rx_buf_ptr(index).add(state.rx_tail) = byte;
    }
    state.rx_tail = next;
    true
}

fn rx_pop(index: usize, state: &mut State) -> Option<u8> {
    if rx_is_empty(state) {
        return None;
    }
    let cap = rx_cap(index);
    // SAFETY: same invariants as rx_push; rx_head < cap and buffer is valid.
    let byte = unsafe { *rx_buf_ptr(index).add(state.rx_head) };
    state.rx_head = (state.rx_head + 1) % cap;
    Some(byte)
}

/// Called from interrupt context. `index`: 0..3 for USART1..4.
///
/// Handles three distinct conditions:
///
/// 1. **RXNE** — a byte is waiting in DR.  Read it and push to the ring.
///
/// 2. **ORE / FE / PE** — the peripheral latched an error on the previous
///    byte.  On HC32F460 these flags are **sticky** and, crucially,
///    `ORE` *freezes further RX interrupts* until it is cleared via the
///    write-only `CORE` bit in CR1.  Before we added this we observed
///    the canonical "one byte then silence until another event" symptom
///    in the AT-modem trace, because the very first byte of a modem
///    response often races with `wait_data_after`'s wake-up and sets
///    `ORE` for the next byte, after which RX simply stops until the
///    next TX happens to prod the peripheral back to life.  The fix is
///    to clear PE/FE/ORE on every ISR, *before* reading DR, so the
///    receiver is unblocked even when the flag was raised without
///    RXNE.
///
/// 3. **TXE** — push the next byte from the TX ring.
pub(crate) fn on_interrupt(index: usize, base: u32) {
    use core::sync::atomic::Ordering::Relaxed;
    RX_IRQ_COUNT[index].fetch_add(1, Relaxed);

    let r = regs_from_base(base);
    let sr = r.sr().read();
    let had_ore = sr.ore().bit();
    if had_ore {
        RX_ORE_COUNT[index].fetch_add(1, Relaxed);
    }

    critical_section::with(|cs| {
        let mut state = STATES[index].borrow(cs).borrow_mut();

        // Read DR *first* — this both clears RXNE and captures the
        // byte the peripheral is holding for us. On HC32F460 the
        // received byte is retained in DR even when ORE has already
        // latched, so reading DR here recovers it instead of
        // dropping it on the floor.
        if sr.rxne().bit() {
            let data = r.dr().read().rdr().bits() as u8;
            rx_push(index, &mut state, data);
            RX_BYTE_COUNT[index].fetch_add(1, Relaxed);

            // Record arrival timestamp so send_at can log "µs since
            // last byte"; this is the cheapest reliable way to
            // distinguish "modem is silent" from "executor/ISR is
            // stuck". Instant::now() reads a 16-bit counter + an
            // atomic — ~20-30 cycles on HC32F460. No critical
            // section needed, we're already inside one.
            //
            // We truncate to u32 because Cortex-M4 has no 64-bit
            // atomics; the micros counter wraps every ~71 minutes,
            // far longer than any AT command ever takes.  We force
            // "0" to mean "never seen a byte" by bumping it to 1 on
            // the improbable exact-wraparound boundary.
            let mut now_us = embassy_time::Instant::now().as_micros() as u32;
            if now_us == 0 {
                now_us = 1;
            }
            let prev = RX_LAST_BYTE_US[index].load(Relaxed);
            RX_LAST_BYTE_US[index].store(now_us, Relaxed);
            if prev != 0 {
                let gap = now_us.wrapping_sub(prev);
                let cur_max = RX_MAX_GAP_US[index].load(Relaxed);
                if gap > cur_max {
                    RX_MAX_GAP_US[index].store(gap, Relaxed);
                }
            }

            RX_WAKERS[index].wake();
        }

        if sr.txe().bit() {
            if let Some(byte) = state.tx_buf.pop() {
                r.dr().write(|w| unsafe { w.tdr().bits(byte as u16) });
            } else {
                r.cr1().modify(|_, w| w.txeie().clear_bit());
            }
            TX_WAKERS[index].wake();
        }
    });

    // Clear sticky error flags *after* draining DR. On HC32F460,
    // writing 1 to CPE/CFE/CORE clears PE/FE/ORE respectively —
    // without this, once ORE latches the receiver stops accepting
    // any new bytes (manual rev1.21: "ORE=1后不能继续接收数据"),
    // producing the classic "first byte arrives, then five seconds
    // of silence until the timeout nudges the peripheral" symptom.
    // We clear all three every time so the ISR is cheap and stays
    // correct even if more than one error is pending.
    if sr.pe().bit() || sr.fe().bit() || had_ore {
        r.cr1()
            .modify(|_, w| w.cpe().set_bit().cfe().set_bit().core().set_bit());
    }
}

/// Enable RX interrupt (RIE) for a USART.
pub fn enable_rx_interrupt(base: u32) {
    regs_from_base(base).cr1().modify(|_, w| w.rie().set_bit());
}

/// Drop everything currently buffered in the RX ring.
///
/// Useful for clients that know a gap in the UART stream has occurred
/// (e.g. modem power-cycle) and want to resynchronise without waiting
/// for the ring to drain naturally.
pub fn drain_rx(index: usize) -> usize {
    let mut dropped = 0;
    critical_section::with(|cs| {
        let mut state = STATES[index].borrow(cs).borrow_mut();
        while rx_pop(index, &mut state).is_some() {
            dropped += 1;
        }
    });
    dropped
}

/// How many bytes are currently waiting in the RX ring.
pub fn rx_available(index: usize) -> usize {
    critical_section::with(|cs| {
        let state = STATES[index].borrow(cs).borrow();
        rx_len(index, &state)
    })
}

/// Total RX ring capacity for this UART (e.g. 6144 for USART2).
pub fn rx_capacity(index: usize) -> usize {
    // Subtract 1 because a power-of-two-style ring keeps one slot empty
    // to distinguish full from empty.
    rx_cap(index).saturating_sub(1)
}

/// Blocking write via the interrupt-driven TX ring buffer.
///
/// Kept for completeness; all AT-modem traffic uses `Uart::blocking_write`
/// (polling TX) to match the production Zephyr driver.
pub fn write_blocking(index: usize, base: u32, buf: &[u8]) {
    let r = regs_from_base(base);
    let mut offset = 0;
    while offset < buf.len() {
        let enqueued = critical_section::with(|cs| {
            let mut state = STATES[index].borrow(cs).borrow_mut();
            let avail = state.tx_buf.available_write();
            if avail == 0 {
                return 0;
            }
            let to_write = avail.min(buf.len() - offset);
            for i in 0..to_write {
                state.tx_buf.push(buf[offset + i]);
            }
            to_write
        });
        if enqueued > 0 {
            r.cr1().modify(|_, w| w.txeie().set_bit());
            offset += enqueued;
        } else {
            cortex_m::asm::nop();
        }
    }
    loop {
        let empty = critical_section::with(|cs| {
            let state = STATES[index].borrow(cs).borrow();
            state.tx_buf.is_empty()
        });
        if empty {
            break;
        }
        cortex_m::asm::nop();
    }
    while !r.sr().read().tc().bit() {
        cortex_m::asm::nop();
    }
}

/// Peek up to `buf.len()` bytes from the head of the RX ring **without
/// consuming** them. Returns the number of bytes copied.
///
/// Callers use this together with [`consume`] to scan for protocol
/// delimiters (e.g. CRLF) and advance only past what they actually
/// process, mirroring the production Zephyr `rb_uart_peek` /
/// `rb_uart_consume` pair.
pub fn peek(index: usize, buf: &mut [u8]) -> usize {
    if buf.is_empty() {
        return 0;
    }
    critical_section::with(|cs| {
        let state = STATES[index].borrow(cs).borrow();
        let cap = rx_cap(index);
        let have = rx_len(index, &state);
        let want = have.min(buf.len());
        if want == 0 {
            return 0;
        }
        let storage = rx_buf_ptr(index);
        // SAFETY: `rx_buf_ptr(index)` points to `RX_STORAGE_n` whose
        // length is exactly `cap`. `rx_head` < cap is invariant.
        // Byte-by-byte copy keeps the logic uncomplicated even when
        // the window wraps around the end of the ring.
        let mut idx = state.rx_head;
        for i in 0..want {
            unsafe {
                buf[i] = *storage.add(idx);
            }
            idx += 1;
            if idx == cap {
                idx = 0;
            }
        }
        want
    })
}

/// Advance the read cursor by up to `len` bytes without returning
/// them. Returns the number of bytes actually dropped (clamped to
/// however many were buffered).
pub fn consume(index: usize, len: usize) -> usize {
    if len == 0 {
        return 0;
    }
    critical_section::with(|cs| {
        let mut state = STATES[index].borrow(cs).borrow_mut();
        let cap = rx_cap(index);
        let have = rx_len(index, &state);
        let drop = have.min(len);
        state.rx_head = (state.rx_head + drop) % cap;
        drop
    })
}

/// Wait asynchronously until the RX ring holds **strictly more than
/// `baseline`** bytes, then return the new fill level.
///
/// Callers that want "wake when new data arrives" pass in the level
/// they most recently observed (e.g. from [`peek`]); that makes the
/// primitive race-free even when new bytes land between the peek
/// and the await. `baseline = 0` reduces to "wait for any data at
/// all".
///
/// Unlike [`read_byte`], this does **not** dequeue anything — it
/// just parks the task on the RX waker and lets the caller decide
/// what to do with the buffered data (peek, consume, drain, …).
pub async fn wait_data_after(index: usize, baseline: usize) -> usize {
    poll_fn(|cx| {
        critical_section::with(|cs| {
            let state = STATES[index].borrow(cs).borrow();
            let n = rx_len(index, &state);
            if n > baseline {
                Poll::Ready(n)
            } else {
                RX_WAKERS[index].register(cx.waker());
                Poll::Pending
            }
        })
    })
    .await
}

/// Async read a single byte from the buffered RX ring.
pub async fn read_byte(index: usize) -> u8 {
    poll_fn(|cx| {
        critical_section::with(|cs| {
            let mut state = STATES[index].borrow(cs).borrow_mut();
            if let Some(byte) = rx_pop(index, &mut state) {
                Poll::Ready(byte)
            } else {
                RX_WAKERS[index].register(cx.waker());
                Poll::Pending
            }
        })
    })
    .await
}

/// Async read into a buffer from the buffered RX ring.
pub async fn read(index: usize, buf: &mut [u8]) -> usize {
    if buf.is_empty() {
        return 0;
    }
    buf[0] = read_byte(index).await;
    let mut n = 1;
    critical_section::with(|cs| {
        let mut state = STATES[index].borrow(cs).borrow_mut();
        while n < buf.len() {
            if let Some(byte) = rx_pop(index, &mut state) {
                buf[n] = byte;
                n += 1;
            } else {
                break;
            }
        }
    });
    n
}

/// Async write a buffer via the buffered TX ring (see note above — most
/// callers should use `Uart::blocking_write` instead).
pub async fn write(index: usize, base: u32, buf: &[u8]) {
    let mut offset = 0;
    while offset < buf.len() {
        let written = poll_fn(|cx| {
            critical_section::with(|cs| {
                let mut state = STATES[index].borrow(cs).borrow_mut();
                let avail = state.tx_buf.available_write();
                if avail == 0 {
                    TX_WAKERS[index].register(cx.waker());
                    Poll::Pending
                } else {
                    let to_write = avail.min(buf.len() - offset);
                    for i in 0..to_write {
                        state.tx_buf.push(buf[offset + i]);
                    }
                    regs_from_base(base).cr1().modify(|_, w| w.txeie().set_bit());
                    Poll::Ready(to_write)
                }
            })
        })
        .await;
        offset += written;
    }
}
