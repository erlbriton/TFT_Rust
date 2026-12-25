use super::consts::*;
use super::spi_init::outs_spi;
use crate::images_content::*;
use crate::ui::UiState;
use crate::ui::*;
use crate::init::fonts::FontDef;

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

        self.set_addr_window(x as u16, y as u16, (x + w - 1) as u16, (y + h - 1) as u16);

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

    pub fn fill_screen(&mut self, color: u16) {
        self.fill_rect(0, 0, ILI9488_TFTWIDTH, ILI9488_TFTHEIGHT, color);
    }
    //----------------------------------------------------------------------------------------------------------
    // Рисуем картинку. Размеры картинки и координаты зашиты в первые четыре значения массива.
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

    // Рисуем картинку с координатами. Размеры зашиты в первые два члена массива.
    pub fn draw_image_at(&mut self, img: &[u16], x: u16, y: u16) {
        let mut w = img[0];
        let mut h = img[1];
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
            defmt::error!(
                "BAD IMAGE: len={} w={} h={} pixels={}",
                img.len(),
                w,
                h,
                pixels.len()
            );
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

    // ----------------- Начальный экран ----------------------------------------
    pub fn screen_first(&mut self, state: &UiState) {
        //Начальный экран
        self.fill_screen(ILI9488_BLACK);
        self.fill_rect(0, 3, 465, 2, ILI9488_CYAN); //горизонт
        self.fill_rect(0, 151, 465, 2, ILI9488_CYAN); //горизонт
        self.fill_rect(0, 5, 2, 148, ILI9488_CYAN); //вертикаль
        self.fill_rect(463, 5, 2, 148, ILI9488_CYAN); //вертикаль
        self.fill_rect(149, 3, 2, 150, ILI9488_CYAN); //вертикаль

        self.draw_image_at(DOTS, 365, 66); //Точки между часами и минутами
        self.draw_image_at(TERMOMETR, 300, 9);
        self.draw_image_at(GRAD_C, 402, 11); //
        self.draw_image_at(GRAD_C, 402, 111); //
        self.draw_image_at(REGULATOR, 290, 110);
        self.draw_image_at(BARBECUE, 430, 9);
        self.draw_image_at(COOLER_0, 200, 73);

        self.draw_image_pos(DIGIT_WHITE[state.new_one_min as usize], ONE_MIN_PLACE); //Изменяем единицы минут
        self.draw_image_pos(DIGIT_WHITE[state.new_dec_min as usize], DEC_MIN_PLACE); //Изменяем десятки минут
        self.draw_image_pos(DIGIT_WHITE[state.new_one_h as usize], ONE_H_PLACE); //Изменяем единицы часов
        self.draw_image_pos(DIGIT_WHITE[state.new_dec_h as usize], DEC_H_PLACE); //Изменяем десятки часов
        self.draw_image_pos(DIGIT_GREEN[state.new_temp1 as usize], TEMP_CURR_ONE_PLACE); //Текущая температура единицы
        self.draw_image_pos(DIGIT_GREEN[state.new_temp2 as usize], TEMP_CURR_TEN_PLACE); //Текущая температура десятки
        self.draw_image_pos( DIGIT_GREEN[state.new_temp3 as usize],TEMP_CURR_HUNDRED_PLACE,); //Текущая температура сотни
        self.draw_image_pos(DIGIT_GREEN[state.new_tempset1 as usize],TEMP_SET_ONE_PLACE,); //Установленная температура единицы
        self.draw_image_pos(DIGIT_GREEN[state.new_tempset2 as usize], TEMP_SET_TEN_PLACE); //Установленная температура десятки
        self.draw_image_pos(DIGIT_GREEN[state.new_tempset3 as usize],TEMP_SET_HUNDRED_PLACE, ); //Установленная температура сотни
        self.draw_image_pos(COOLER_0, COOLER_0_PLACE);
    }

    // ---------------Включаем точки на часах---------------
    pub fn count_watch(&mut self, state: &mut UiState, on: bool) {
        if on {
            state.dots_blinking = true;
        } else {
            state.dots_blinking = false;
            state.dots_visible = true;
            self.draw_image_pos(DOTS, DOTS_PLACE);
        }
    }

    pub fn draw_turn_off(&mut self, state: &mut UiState) {
        // Остановить мигание точек и кулер (пока через состояние; анимация — в on_tick)
        state.dots_blinking = false;
        state.old_watch = None;
        state.cooler_on = false;

        self.draw_image_pos(DOTS_OFF, DOTS_PLACE);
        self.draw_image_pos(OFF, OFF_PLACE);
        self.fill_rect(0, 0, 465, 2, ILI9488_CYAN);
        self.fill_rect(0, 148, 465, 2, ILI9488_CYAN);
        self.fill_rect(0, 2, 2, 148, ILI9488_CYAN);
        self.fill_rect(463, 2, 2, 148, ILI9488_CYAN);
        self.draw_image_pos(GRAD_BIG, GRAD_BIG_PLACE);
        self.draw_image_pos(TERMOMETR_BIG, TERMOMETR_BIG_PLACE);
        self.draw_image_pos(TERMOMETR_BIG, TERMOMETR_BIG_PLACE);
        self.draw_image_pos(DIGIT_BIG[state.new_temp1 as usize], TEMP_CURR_ONE_BIG_PLACE);
        self.draw_image_pos(DIGIT_BIG[state.new_temp2 as usize], TEMP_CURR_TEN_BIG_PLACE);
        self.draw_image_pos(DIGIT_BIG[state.new_temp3 as usize], TEMP_CURR_HUNDRED_BIG_PLACE);
    }

    // Рамка вокруг часов
    pub fn count_mode_2(&mut self, new_mode_2: bool) {
    let color = if new_mode_2 {
        ILI9488_RED
    } else {
        ILI9488_BLACK
    };

    self.fill_rect(312, 50, 110, 3, color);
    self.fill_rect(312, 53, 3, 47, color);
    self.fill_rect(312, 100, 110, 3, color);
    self.fill_rect(419, 53, 3, 47, color);
}

// fn char_to_index(c: char) -> u8 {
//     match c {
//         ' ' => 0,
//         'А'..='Я' => (c as u32 - 'А' as u32) as u8 + 1,
//         'а'..='п' => (c as u32 - 'а' as u32) as u8 + 1,
//         'р'..='я' => (c as u32 - 'р' as u32) as u8 + 17,
//         _ => 0,
//     }
// }

pub fn write_char(
    &mut self,
    x: u16,
    y: u16,
    index: u8,
    font: FontDef,
    color: u16,
    bgcolor: u16,
) {
    self.set_addr_window(
        x,
        y,
        x + font.width as u16 - 1,
        y + font.height as u16 - 1,
    );

    let height = font.height as usize;
    let width = font.width as usize;

    for i in 0..height {
        let b = font.data[index as usize * height + i];
        for j in 0..width {
            if (b & (0x8000u16 >> j)) != 0 {
                self.write_16_bit_color(color);
            } else {
                self.write_16_bit_color(bgcolor);
            }
        }
    }
}

pub fn write_string(
    &mut self,
    mut x: u16,
    y: u16,
    s: &str,
    font: FontDef,
    color: u16,
    bgcolor: u16,
) {
    for c in s.chars() {
        let index = char_to_index(c);
        self.write_char(x, y, index, font, color, bgcolor);
        x += font.width as u16;
        if x + font.width as u16 >= ILI9488_TFTWIDTH as u16 {
            break;
        }
    }
}

    // Функция для работы подобия #define
    pub fn draw_image_pos(&mut self, img: &[u16], pos: Pos) {
        self.draw_image_at(img, pos.x, pos.y);
    }
}

fn char_to_index(c: char) -> u8 {
    match c {
        ' ' => 0,
        'А'..='Я' => (c as u32 - 'А' as u32) as u8 + 1,
        'а'..='п' => (c as u32 - 'а' as u32) as u8 + 1,
        'р'..='я' => (c as u32 - 'р' as u32) as u8 + 17,
        _ => 0,
    }
}
//-----------------------------Делаем подобие #define------------------------------------------------------------
#[derive(Clone, Copy)]
pub struct Pos {
    x: u16,
    y: u16,
}
pub const ONE_MIN_PLACE: Pos = Pos { x: 397, y: 56 }; // Позиция единиц минут
pub const DEC_MIN_PLACE: Pos = Pos { x: 375, y: 56 }; // Позиция десятков минут
pub const ONE_H_PLACE: Pos = Pos { x: 340, y: 56 }; // Позиция единиц часов
pub const DEC_H_PLACE: Pos = Pos { x: 318, y: 56 }; // Позиция десятков часов
pub const TEMP_CURR_ONE_PLACE: Pos = Pos { x: 378, y: 11 }; // Позиция единиц текущей температуры
pub const TEMP_CURR_TEN_PLACE: Pos = Pos { x: 360, y: 11 }; // Позиция десяток текущей температуры
pub const TEMP_CURR_HUNDRED_PLACE: Pos = Pos { x: 342, y: 11 }; // Позиция сотен текущей температуры
pub const TEMP_SET_ONE_PLACE: Pos = Pos { x: 378, y: 111 }; // Позиция единиц установленной температуры
pub const TEMP_SET_TEN_PLACE: Pos = Pos { x: 360, y: 111 }; // Позиция десятков установленной температуры
pub const TEMP_SET_HUNDRED_PLACE: Pos = Pos { x: 342, y: 111 }; // Позиция сотен установленной температуры
pub const ANIMAL_PLACE: Pos = Pos { x: 8, y: 35 }; // Позиция животного
pub const WORD_PLACE: Pos = Pos { x: 170, y: 11 }; // Позиция слова
pub const DOTS_PLACE: Pos = Pos { x: 365, y: 66 }; //  
pub const GRAD_BIG_PLACE: Pos = Pos { x: 405, y: 47 }; // 
pub const TERMOMETR_BIG_PLACE: Pos = Pos { x: 250, y: 38 }; //
pub const OFF_PLACE: Pos = Pos { x: 2, y: 5 }; // Кот - повар
pub const COOLER_0_PLACE: Pos = Pos { x: 200, y: 73 };
pub const COOLER_180_PLACE: Pos = Pos { x: 200, y: 73 };
pub const TEMP_CURR_ONE_BIG_PLACE: Pos = Pos { x: 370, y: 43 };
pub const TEMP_CURR_TEN_BIG_PLACE: Pos = Pos { x: 335, y: 43 };
pub const TEMP_CURR_HUNDRED_BIG_PLACE: Pos = Pos { x: 300, y: 43 };
pub const FIRE_0_PLACE: Pos = Pos { x: 2, y: 127 };
pub const FIRE_90_PLACE: Pos = Pos { x: 125, y: 5 };
pub const FIRE_180_PLACE: Pos = Pos { x: 2, y: 5 };
pub const VNIMANIE_PLACE: Pos = Pos { x: 150, y: 11 };

//---------------------------------------------------------------------------------------------------------------
