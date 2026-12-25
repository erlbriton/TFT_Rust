#![no_std]
#![no_main]

mod images_content;
mod init;
mod uart_rx;
mod ui;

use defmt_rtt as _;
use embassy_executor::Spawner;
use embassy_futures::select::{select, Either};
use embassy_time::{Duration, Instant, Timer};
use panic_probe as _;

use init::consts::ILI9488_BLACK;
use init::system_init::init_mcu;
use init::uart_init::init_uart1_rx;
use uart_rx::uart1_rx_task;

#[embassy_executor::main]
async fn main(spawner: Spawner) {
    let p = init_mcu();

    let uart1_rx = init_uart1_rx(p.USART1, p.PA10, p.DMA2_CH2);
    spawner.spawn(uart1_rx_task(uart1_rx).unwrap());

    // Инициализация дисплея: SPI1 + CS(PB1) + DC(PC4) + RST(PB0)
    let mut display = init::spi_init::init_outs(p.PB0, p.PB1, p.PC4, p.SPI1, p.PA5, p.PA7);
    let mut state = ui::UiState::default();

    display.init_9488().await;
    display.fill_screen(ILI9488_BLACK);
    display.screen_first(&mut state);

    let mut next_tick = Instant::now();

    loop {
        let now = Instant::now();
        let delay = if next_tick > now {
            next_tick - now
        } else {
            Duration::from_ticks(0)
        };

        match select(uart_rx::RX_CHANNEL.receive(), Timer::after(delay)).await {
            Either::First(packet) => {
                ui::check_images(&mut display, &mut state, &packet);
            }
            Either::Second(()) => {
                ui::on_tick(&mut display, &mut state);
                next_tick += Duration::from_millis(500);
                if next_tick < Instant::now() {
                    next_tick = Instant::now();
                }
            }
        }
    }
}