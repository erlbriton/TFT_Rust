use embassy_stm32::gpio::{Level, Output, Speed};
use embassy_stm32::peripherals::{PB0, PB1, PB9, PC4, PC6};
use embassy_stm32::Peri;

pub struct Leds<'d> {
    pub led_rst: Output<'d>,
    #[allow(dead_code)]
    pub led_cs: Output<'d>,
    pub led_line: Output<'d>,
    pub led_dc: Output<'d>,
    pub led_pwm: Output<'d>,
}

pub fn init_leds(
    pb0: Peri<'static, PB0>,
    pb1: Peri<'static, PB1>,
    pb9: Peri<'static, PB9>,
    pc4: Peri<'static, PC4>,
    pc6: Peri<'static, PC6>,
) -> Leds<'static> {
    let led_rst = Output::new(pb0, Level::High, Speed::High);
    let led_cs = Output::new(pb1, Level::High, Speed::High);
    let led_line = Output::new(pb9, Level::High, Speed::Low);
    let led_dc = Output::new(pc4, Level::High, Speed::High);
    let led_pwm = Output::new(pc6, Level::High, Speed::Low);

    Leds { led_rst, led_cs,  led_line, led_dc, led_pwm }
}