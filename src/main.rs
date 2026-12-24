#![no_std]
#![no_main]

mod images_content;
mod init;
mod uart_rx;
mod ui;

use defmt_rtt as _;
use embassy_executor::Spawner;
use embassy_stm32::Config;
use embassy_stm32::rcc::{AHBPrescaler, APBPrescaler, Hse, HseMode, Pll, PllMul, PllPDiv, PllPreDiv, PllQDiv, PllSource, Sysclk,};
use embassy_stm32::time::Hertz;
use images_content::*;
use init::consts::*;
use init::timers_init::init_tim2;
use init::timers_init::init_tim4;
use init::timers_init::init_tim5;
use init::uart_init::init_uart1_rx;
use panic_probe as _;
use uart_rx::{PACKET_SIZE, uart1_rx_task};
use embassy_futures::select::{select, Either};
use embassy_time::{Duration, Instant, Timer};

#[embassy_executor::main]
async fn main(spawner: Spawner) {
    let mut config = Config::default();
    config.rcc.hse = Some(Hse {
        freq: Hertz(8_000_000),
        mode: HseMode::Oscillator,
    });
    config.rcc.pll_src = PllSource::HSE;
    config.rcc.pll = Some(Pll {
        prediv: PllPreDiv::DIV8,
        mul: PllMul::MUL336,
        divp: Some(PllPDiv::DIV2),
        divq: Some(PllQDiv::DIV7),
        divr: None,
    });
    config.rcc.ahb_pre = AHBPrescaler::DIV1;
    config.rcc.apb1_pre = APBPrescaler::DIV4;
    config.rcc.apb2_pre = APBPrescaler::DIV2;
    config.rcc.sys = Sysclk::PLL1_P;

    let p = embassy_stm32::init(config);

    //  let uart1_rx = init_uart1_rx(p.USART1, p.PA10, p.DMA2_CH2);

    let mut uart1_rx = init_uart1_rx(p.USART1, p.PA10, p.DMA2_CH2); //  
    spawner.spawn(uart1_rx_task(uart1_rx).unwrap());
    defmt::info!("spawn done, starting display init");

    // Инициализация дисплея: SPI1 + CS(PB1) + DC(PC4) + RST(PB0)
    let mut display = init::spi_init::init_outs(p.PB0, p.PB1, p.PC4, p.SPI1, p.PA5, p.PA7);

    let mut state = ui::UiState::default();

    display.init_9488().await;

    display.fill_screen(ILI9488_BLACK);
    display.screen_first(&mut state);

    let mut packet = [0u8; PACKET_SIZE];

    let mut state = ui::UiState::default();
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
