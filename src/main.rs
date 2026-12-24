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

    // let mut tim2 = init_tim2(p.TIM2);
    // let _ = &mut tim2;

    // let mut tim4 = init_tim4(p.TIM4);
    // let _ = &mut tim4;

    // let mut tim5 = init_tim5(p.TIM5);
    // let _ = &mut tim5;

    //  let uart1_rx = init_uart1_rx(p.USART1, p.PA10, p.DMA2_CH2);

    let mut uart1_rx = init_uart1_rx(p.USART1, p.PA10, p.DMA2_CH2); //  
    spawner.spawn(uart1_rx_task(uart1_rx).unwrap());
    defmt::info!("spawn done, starting display init");

    // Инициализация дисплея: SPI1 + CS(PB1) + DC(PC4) + RST(PB0)
    let mut display = init::spi_init::init_outs(p.PB0, p.PB1, p.PC4, p.SPI1, p.PA5, p.PA7);

    // tim2.stop();
    // tim2.enable_update_interrupt(false);
    // tim5.stop();
    // tim5.enable_update_interrupt(false);

    display.init_9488().await;

    display.fill_screen(ILI9488_BLACK);
    display.fill_rect(0, 3, 465, 2, ILI9488_CYAN);
    display.fill_rect(0, 151, 465, 2, ILI9488_CYAN);
    display.fill_rect(0, 5, 2, 148, ILI9488_CYAN);
    display.fill_rect(463, 5, 2, 148, ILI9488_CYAN);
    display.fill_rect(149, 3, 2, 150, ILI9488_CYAN);

    display.draw_image_at(BARBECUE, 426, 9);
    display.draw_image_at(TERMOMETR, 300, 9);
    display.draw_image_at(REGULATOR, 290, 110);

    display.draw_image_at(ZERO_GREEN, 342, 11); //Текущая
    display.draw_image_at(ZERO_GREEN, 360, 11); //темпера
    display.draw_image_at(ZERO_GREEN, 378, 11); //тура

    display.draw_image_at(ZERO_GREEN, 342, 111); //Установленная
    display.draw_image_at(ZERO_GREEN, 360, 111); //темпера
    display.draw_image_at(ZERO_GREEN, 378, 111); //тура
    
    display.draw_image_at(ZERO_WHITE, 318, 56); //Время
    display.draw_image_at(ZERO_WHITE, 340, 56); //--||--
    display.draw_image_at(ZERO_WHITE, 375, 56); //--||--
    display.draw_image_at(ZERO_WHITE, 397, 56); //--||--

    display.draw_image_at(DOTS, 365, 66);

    display.draw_image_at(GRAD_C, 402, 11);
    display.draw_image_at(GRAD_C, 402, 111);

    let mut packet = [0u8; PACKET_SIZE];

    let mut state = ui::UiState::default();
    let mut next_tick = Instant::now();

    //display.draw_turn_off(&mut state);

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
