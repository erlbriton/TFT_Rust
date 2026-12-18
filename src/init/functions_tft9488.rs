use super::consts::*;
use super::spi_init::outs_spi;

impl<'d> outs_spi<'d> {
    pub fn set_addr_window(&mut self, x0: u16, y0: u16, x1: u16, y1: u16) {
        self.writecommand(ILI9488_CASET); // Column addr set
        self.writedata(&[(x0 >> 8) as u8]);
        self.writedata(&[(x0 & 0xFF) as u8]); // XSTART
        self.writedata(&[(x1 >> 8) as u8]);
        self.writedata(&[(x1 & 0xFF) as u8]); // XEND

        self.writecommand(ILI9488_PASET); // Row addr set
        self.writedata(&[(y0 >> 8) as u8]);
        self.writedata(&[(y0 & 0xFF) as u8]); // YSTART
        self.writedata(&[(y1 >> 8) as u8]);
        self.writedata(&[(y1 & 0xFF) as u8]); // YEND

        self.writecommand(ILI9488_RAMWR); // write to RAM
    }

    pub fn write_16_bit_color(&mut self, color: u16) {
        let r5 = ((color & 0xF800) >> 11) as u16;
        let g6 = ((color & 0x07E0) >> 5) as u16;
        let b5 = (color & 0x001F) as u16;

        let r = (r5 * 255 / 31) as u8;
        let g = (g6 * 255 / 63) as u8;
        let b = (b5 * 255 / 31) as u8;

        self.writedata(&[r]);
        self.writedata(&[g]);
        self.writedata(&[b]);
    }

    pub fn fill_rect(&mut self, x: i16, y: i16, mut w: i16, mut h: i16, color: u16) {
    if w <= 0 || h <= 0 {
        return;
    }
    if (x + w - 1) >= ILI9488_TFTWIDTH {
        w = ILI9488_TFTWIDTH - x;
    }
    if (y + h - 1) >= ILI9488_TFTHEIGHT {
        h = ILI9488_TFTHEIGHT - y;
    }
    if w <= 0 || h <= 0 {
        return;
    }

    self.set_addr_window(
        x as u16,
        y as u16,
        (x + w - 1) as u16,
        (y + h - 1) as u16,
    );

    // Преобразование цвета — один раз на всю заливку, а не на каждый пиксель
    let r5 = ((color & 0xF800) >> 11) as u16;
    let g6 = ((color & 0x07E0) >> 5) as u16;
    let b5 = (color & 0x001F) as u16;
    let r = (r5 * 255 / 31) as u8;
    let g = (g6 * 255 / 63) as u8;
    let b = (b5 * 255 / 31) as u8;

    // Готовим буфер одной строки: w пикселей по 3 байта
    let mut row_buf = [0u8; 480 * 3];
    let row_len = (w as usize) * 3;
    for i in 0..(w as usize) {
        row_buf[i * 3] = r;
        row_buf[i * 3 + 1] = g;
        row_buf[i * 3 + 2] = b;
    }

    // CS низкий и DC высокий на весь поток данных
    self.out_cs.set_low();
    self.out_dc.set_high();
    for _ in 0..h {
        self.out_spi.blocking_write(&row_buf[..row_len]).unwrap();
    }
    self.out_cs.set_high();
}

    pub fn fill_screen(&mut self, color: u16){
	        self.fill_rect(0, 0,  ILI9488_TFTWIDTH, ILI9488_TFTHEIGHT, color);
	      }
  //----------------------------------------------------------------------------------------------------------        
 // Рисуем картинку
         pub fn draw_image(&mut self, img: &[u16]) {
    // Извлекаем координаты и размеры из начала массива
    let mut x = img[0];
    let mut y = img[1];
    let mut w = img[2];
    let mut h = img[3];
    
    // Пиксели начинаются с 5-го элемента (индекс 4)
    let pixels = &img[4..];

    // Clipping (обрезка)
    if x >= ILI9488_TFTWIDTH as u16 || y >= ILI9488_TFTHEIGHT as u16 {
        return;
    }
    if (x + w - 1) >= ILI9488_TFTWIDTH as u16 {
        w = ILI9488_TFTWIDTH as u16 - x;
    }
    if (y + h - 1) >= ILI9488_TFTHEIGHT as u16 {
        h = ILI9488_TFTHEIGHT as u16 - y;
    }

    self.set_addr_window(x, y, x + w - 1, y + h - 1);

    let mut linebuff = [0u8; ILI9488_TFTWIDTH as usize * 3];
    let mut count: usize = 0;

    for _ in 0..h {
        let mut pixcount: usize = 0;
        for _ in 0..w {
            let color = pixels[count];
            count += 1;

            linebuff[pixcount] = (((color & 0xF800) >> 11) * 255 / 31) as u8;
            pixcount += 1;
            linebuff[pixcount] = (((color & 0x07E0) >> 5) * 255 / 63) as u8;
            pixcount += 1;
            linebuff[pixcount] = ((color & 0x001F) * 255 / 31) as u8;
            pixcount += 1;
        }
        for b in 0..(w as usize * 3) {
            self.writedata(&[linebuff[b]]);
        }
    }
}
//-------------------------------------------------------------------------------------------------
// Рисуем картинку с координатами
pub fn draw_image_at(&mut self, img: &[u16], x: u16, y: u16) {
    let mut w = img[0];
    let mut h = img[1];
//--------------------------------------------------------------------------------------------------
defmt::info!(
    "draw: len={} w={} h={} first4={:#x},{:#x},{:#x},{:#x} ptr={:#x}",
    img.len(), w, h, img[0], img[1], img[2], img[3], img.as_ptr() as usize
);
//---------------------------------------------------------------------------------------------------------
    let pixels = &img[2..];

    // rudimentary clipping
    if x >= ILI9488_TFTWIDTH as u16 || y >= ILI9488_TFTHEIGHT as u16 {
        return;
    }
    if (x + w - 1) >= ILI9488_TFTWIDTH as u16 {
        w = ILI9488_TFTWIDTH as u16 - x;
    }
    if (y + h - 1) >= ILI9488_TFTHEIGHT as u16 {
        h = ILI9488_TFTHEIGHT as u16 - y;
    }

    self.set_addr_window(x, y, x + w - 1, y + h - 1);

    let mut linebuff = [0u8; ILI9488_TFTWIDTH as usize * 3];
    let mut count: usize = 0;
//------------------------------------------------------------------------------------------
if (w as usize) * (h as usize) > pixels.len() {
    defmt::error!("BAD IMAGE: len={} w={} h={} pixels={}", img.len(), w, h, pixels.len());
    return;
}
    //------------------------------------------------------------------------------------
    for _ in 0..h {
        let mut pixcount: usize = 0;
        for _ in 0..w {
            let color = pixels[count];
            count += 1;

            linebuff[pixcount] = (((color & 0xF800) >> 11) * 255 / 31) as u8;
            pixcount += 1;
            linebuff[pixcount] = (((color & 0x07E0) >> 5) * 255 / 63) as u8;
            pixcount += 1;
            linebuff[pixcount] = ((color & 0x001F) * 255 / 31) as u8;
            pixcount += 1;
        }
        for b in 0..(w as usize * 3) {
            self.writedata(&[linebuff[b]]);
        }
    }
}

}