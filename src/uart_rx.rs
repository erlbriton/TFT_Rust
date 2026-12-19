use core::cell::RefCell;
use core::sync::atomic::{AtomicBool, Ordering};
use embassy_stm32::mode::Async;
use embassy_stm32::usart::UartRx;
use embassy_sync::blocking_mutex::raw::CriticalSectionRawMutex;
use embassy_sync::blocking_mutex::Mutex;

pub const PACKET_SIZE: usize = 21;
const MARKER: u8 = 151;

static DATA_READY: AtomicBool = AtomicBool::new(false);
static VALID_PACKET: Mutex<CriticalSectionRawMutex, RefCell<[u8; PACKET_SIZE]>> =
    Mutex::new(RefCell::new([0u8; PACKET_SIZE]));

#[embassy_executor::task]
pub async fn uart1_rx_task(mut uart1_rx: UartRx<'static, Async>) {
    let mut rx_buf = [0u8; 64];

    loop {
        match uart1_rx.read_until_idle(&mut rx_buf).await {
            Ok(len) if len >= PACKET_SIZE => {
                let frame = &rx_buf[..PACKET_SIZE];
                if frame[0] == MARKER && frame[20] == MARKER {
                    VALID_PACKET.lock(|cell| {
                        cell.borrow_mut().copy_from_slice(frame);
                    });
                    DATA_READY.store(true, Ordering::Release);
                }
            }
            Ok(_) => {}
            Err(_) => {}
        }
    }
}

pub fn take_valid_packet(out: &mut [u8; PACKET_SIZE]) -> bool {
    if !DATA_READY.swap(false, Ordering::AcqRel) {
        return false;
    }

    VALID_PACKET.lock(|cell| {
        out.copy_from_slice(&*cell.borrow());
    });
    true
}
