use embassy_stm32::dma::InterruptHandler as DmaInterruptHandler;
use embassy_stm32::peripherals::{DMA2_CH2, DMA2_CH7, PA10, PA9, USART1};
use embassy_stm32::usart::{Config, InterruptHandler as UsartInterruptHandler, Uart};
use embassy_stm32::{bind_interrupts, Peri};

bind_interrupts!(pub struct Irqs {
    USART1 => UsartInterruptHandler<USART1>;
    DMA2_STREAM2 => DmaInterruptHandler<DMA2_CH2>;
});

pub fn init_uart1_rx(
    usart1: Peri<'static, USART1>,
    rx: Peri<'static, PA10>,
    rx_dma: Peri<'static, DMA2_CH2>,
) -> embassy_stm32::usart::UartRx<'static, embassy_stm32::mode::Async> {
    let mut config = Config::default();
    config.baudrate = 115200;

    embassy_stm32::usart::UartRx::new(
        usart1,
        rx,
        rx_dma,
        Irqs,
        config,
    )
    .unwrap()
}


