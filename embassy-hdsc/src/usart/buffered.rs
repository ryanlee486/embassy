use core::cell::RefCell;
use core::future::poll_fn;
use core::task::Poll;

use critical_section::Mutex;
use embassy_sync::waitqueue::AtomicWaker;

use super::{CR1_OFFSET, DR_OFFSET, SR_OFFSET};

const SR_RXNE: u32 = 1 << 5;
const SR_TXE: u32 = 1 << 7;

const CR1_RXNEIE: u32 = 1 << 5;
const CR1_TXEIE: u32 = 1 << 7;

const RING_BUF_SIZE: usize = 256;

struct RingBuf {
    buf: [u8; RING_BUF_SIZE],
    head: usize,
    tail: usize,
}

impl RingBuf {
    const fn new() -> Self {
        Self {
            buf: [0; RING_BUF_SIZE],
            head: 0,
            tail: 0,
        }
    }

    fn is_empty(&self) -> bool {
        self.head == self.tail
    }

    fn is_full(&self) -> bool {
        ((self.tail + 1) % RING_BUF_SIZE) == self.head
    }

    fn push(&mut self, byte: u8) -> bool {
        if self.is_full() {
            return false;
        }
        self.buf[self.tail] = byte;
        self.tail = (self.tail + 1) % RING_BUF_SIZE;
        true
    }

    fn pop(&mut self) -> Option<u8> {
        if self.is_empty() {
            return None;
        }
        let byte = self.buf[self.head];
        self.head = (self.head + 1) % RING_BUF_SIZE;
        Some(byte)
    }

    fn available_write(&self) -> usize {
        if self.tail >= self.head {
            RING_BUF_SIZE - 1 - (self.tail - self.head)
        } else {
            self.head - self.tail - 1
        }
    }
}

struct State {
    rx_buf: RingBuf,
    tx_buf: RingBuf,
}

/// Per-USART buffered state (4 instances max)
static STATES: [Mutex<RefCell<State>>; 4] = [
    Mutex::new(RefCell::new(State {
        rx_buf: RingBuf::new(),
        tx_buf: RingBuf::new(),
    })),
    Mutex::new(RefCell::new(State {
        rx_buf: RingBuf::new(),
        tx_buf: RingBuf::new(),
    })),
    Mutex::new(RefCell::new(State {
        rx_buf: RingBuf::new(),
        tx_buf: RingBuf::new(),
    })),
    Mutex::new(RefCell::new(State {
        rx_buf: RingBuf::new(),
        tx_buf: RingBuf::new(),
    })),
];

static RX_WAKERS: [AtomicWaker; 4] = [const { AtomicWaker::new() }; 4];
static TX_WAKERS: [AtomicWaker; 4] = [const { AtomicWaker::new() }; 4];

fn read_reg(base: u32, offset: usize) -> u32 {
    unsafe { core::ptr::read_volatile((base as usize + offset) as *const u32) }
}

fn write_reg(base: u32, offset: usize, val: u32) {
    unsafe { core::ptr::write_volatile((base as usize + offset) as *mut u32, val) }
}

/// Called from interrupt context. `index`: 0..3 for USART1..4.
pub(crate) fn on_interrupt(index: usize, base: u32) {
    let sr = read_reg(base, SR_OFFSET);

    critical_section::with(|cs| {
        let mut state = STATES[index].borrow(cs).borrow_mut();

        if sr & SR_RXNE != 0 {
            let data = ((read_reg(base, DR_OFFSET) >> 16) & 0xFF) as u8;
            state.rx_buf.push(data);
            RX_WAKERS[index].wake();
        }

        if sr & SR_TXE != 0 {
            if let Some(byte) = state.tx_buf.pop() {
                write_reg(base, DR_OFFSET, byte as u32);
            } else {
                // No more data — disable TXE interrupt
                let cr1 = read_reg(base, CR1_OFFSET);
                write_reg(base, CR1_OFFSET, cr1 & !CR1_TXEIE);
            }
            TX_WAKERS[index].wake();
        }
    });
}

/// Enable RX interrupt (RXNEIE) for a USART.
pub fn enable_rx_interrupt(base: u32) {
    let cr1 = read_reg(base, CR1_OFFSET);
    write_reg(base, CR1_OFFSET, cr1 | CR1_RXNEIE);
}

/// Async read a single byte from the buffered RX ring.
pub async fn read_byte(index: usize) -> u8 {
    poll_fn(|cx| {
        critical_section::with(|cs| {
            let mut state = STATES[index].borrow(cs).borrow_mut();
            if let Some(byte) = state.rx_buf.pop() {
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
    // Wait for at least one byte
    buf[0] = read_byte(index).await;
    let mut n = 1;
    // Drain whatever else is available without waiting
    critical_section::with(|cs| {
        let mut state = STATES[index].borrow(cs).borrow_mut();
        while n < buf.len() {
            if let Some(byte) = state.rx_buf.pop() {
                buf[n] = byte;
                n += 1;
            } else {
                break;
            }
        }
    });
    n
}

/// Async write a buffer via the buffered TX ring.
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
                    // Enable TXE interrupt to start draining
                    let cr1 = read_reg(base, CR1_OFFSET);
                    write_reg(base, CR1_OFFSET, cr1 | CR1_TXEIE);
                    Poll::Ready(to_write)
                }
            })
        })
        .await;
        offset += written;
    }
}
