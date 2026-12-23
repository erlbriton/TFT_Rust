use embassy_stm32::mode::Async;
use embassy_stm32::usart::UartRx;
use embassy_sync::blocking_mutex::raw::CriticalSectionRawMutex;
use embassy_sync::channel::Channel;

pub const PACKET_SIZE: usize = 21;
const MARKER: u8 = 151;

// Канал, через который задача приёма передаёт валидные пакеты в main.
// 4 — ёмкость очереди (сколько пакетов может накопиться, если main занят).
pub static RX_CHANNEL: Channel<CriticalSectionRawMutex, [u8; PACKET_SIZE], 4> =
    Channel::new();

#[embassy_executor::task]
pub async fn uart1_rx_task(mut uart1_rx: UartRx<'static, Async>) {
    let mut rx_buf = [0u8; 64];
    defmt::info!("uart1_rx_task alive");

    loop {
        match uart1_rx.read_until_idle(&mut rx_buf).await {
            Ok(len) => {
                defmt::warn!("rx ok len={}", len);
                if len >= PACKET_SIZE {
                    let frame = &rx_buf[..PACKET_SIZE];
                    if frame[0] == MARKER && frame[20] == MARKER {
                        let mut packet = [0u8; PACKET_SIZE];
                        packet.copy_from_slice(frame);
                        RX_CHANNEL.send(packet).await;
                    }
                }
            }
            Err(e) => {
                defmt::warn!("rx err={:?}", defmt::Debug2Format(&e));
            }
        }
    }
}