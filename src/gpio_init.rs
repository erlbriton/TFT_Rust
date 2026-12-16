use embassy_stm32::gpio::{Level, Output, Speed};
use embassy_stm32::peripherals::{PB9, PC6};
use embassy_stm32::Peri;

pub struct Leds<'d> {
    #[allow(dead_code)]
    pub led_line: Output<'d>,
    pub led_pwm: Output<'d>,
}

pub fn init_leds(
    pb9: Peri<'static, PB9>,
    pc6: Peri<'static, PC6>,
) -> Leds<'static> {
    let led_line = Output::new(pb9, Level::High, Speed::Low);
    let led_pwm = Output::new(pc6, Level::High, Speed::Low);

    Leds { led_line, led_pwm }
}