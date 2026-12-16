use embassy_stm32::Peri;
use embassy_stm32::gpio::{Level, Output, Speed};
use embassy_stm32::mode::Blocking;
use embassy_stm32::peripherals::{PA5, PA7, PB0, PB1, PC4, SPI1};
use embassy_stm32::spi::mode::Master;
use embassy_stm32::spi::{BitOrder, Config as SpiConfig, MODE_1, Spi};
use embassy_stm32::time::Hertz;
use embassy_time::Timer;

pub struct outs_spi<'d> {
    pub out_rst: Output<'d>,
    pub out_cs: Output<'d>,
    pub out_dc: Output<'d>,
    pub out_spi: Spi<'d, Blocking, Master>,
}

pub fn init_outs(
    pb0: Peri<'static, PB0>,
    pb1: Peri<'static, PB1>,
    pc4: Peri<'static, PC4>,
    spi1: Peri<'static, SPI1>,
    pa5: Peri<'static, PA5>,
    pa7: Peri<'static, PA7>,
) -> outs_spi<'static> {
    let mut config = SpiConfig::default();
    config.mode = MODE_1; // CPOL Low, CPHA 1 Edge
    config.bit_order = BitOrder::MsbFirst; // First Bit: MSB First
    config.frequency = Hertz(42_000_000); // Prescaler 2 -> 42 MHz

    // NSS Software: аппаратный NSS не используется, CS дёргаем через out_cs
    let out_spi = Spi::new_blocking_txonly(spi1, pa5, pa7, config);

    let out_rst = Output::new(pb0, Level::High, Speed::High);
    let out_cs = Output::new(pb1, Level::High, Speed::High);
    let out_dc = Output::new(pc4, Level::High, Speed::High);

    outs_spi {
        out_rst,
        out_cs,
        out_dc,
        out_spi,
    }
}

impl<'d> outs_spi<'d> {
    pub async fn reset(&mut self) {
        self.out_rst.set_low();
        Timer::after_millis(10).await;
        self.out_rst.set_high();
        Timer::after_millis(120).await;
    }

    pub fn writecommand(&mut self, cmd: u8) {
        self.out_dc.set_low();
        self.out_cs.set_low();
        self.out_spi.blocking_write(&[cmd]).unwrap();
        self.out_cs.set_high();
    }

    pub fn writedata(&mut self, data: &[u8]) {
        self.out_dc.set_high();
        self.out_cs.set_low();
        self.out_spi.blocking_write(data).unwrap();
        self.out_cs.set_high();
    }
}

impl<'d> outs_spi<'d> {
    pub async fn init_9488(&mut self) {
        self.reset().await;
        Timer::after_millis(1000).await;
        self.writecommand(0xE0); // Positive Gamma Control

        self.writedata(&[
            0x00, 0x03, 0x03, 0x09, 0x08, 0x16, 0x0A, 0x3F, 0x78, 0x4C, 0x09, 0x0A, 0x08, 0x16,
            0x1A, 0x0F,
        ]);

        self.writecommand(0xE0); // Negative Gamma Control

        self.writedata(&[
    0x00, 0x16, 0x19, 0x03, 0x0F, 0x05, 0x32, 0x45, 0x46, 0x04, 0x0E, 0x0D, 0x35, 0x37,
    0x0F,
]);

        self.writecommand(0xC0); // Power Control 1
    }
}
