use crate::images_content::*;
use crate::init::consts::*;
use crate::init::spi_init::outs_spi;
use embassy_time::Instant;
use crate::init::functions_tft9488::*;

#[derive(Default)]
pub struct UiState {
    pub new_one_min: u8,
    pub new_dec_min: u8,
    pub new_one_h: u8,
    pub new_dec_h: u8,
    pub new_temp1: u8,
    pub new_temp2: u8,
    pub new_temp3: u8,
    pub new_tempset1: u8,
    pub new_tempset2: u8,
    pub new_tempset3: u8,
    pub new_set: u8,
    pub new_watch: bool, //Точки в часах
    pub new_fire: bool,
    pub new_fire_90: bool,
    pub new_fire_180: bool,
    pub new_tmp_plt1: u8,
    pub new_tmp_plt2: u8,
    pub new_mode_2: bool, //Рамка вокруг часов
    pub error: u8,
    pub last_force_state: bool, // Храним предыдущее состояние (0-норма, 1-ошибка)
    pub last_drawn_error: Option<u8>, // Храним, что нарисовали в прошлый раз
    pub var_off: bool,
    pub old_watch: Option<bool>, 
}

pub static ANIMALS: [&[u16]; 11] = [
    CONVEKCIA, COW, TEA, TERMO, LAMB, HEN, PIG, RABBIT, FISH, CAP, BEAR,
];

pub static COOLER: [&[u16]; 2] = [COOLER_0, COOLER_180];

pub static DIGIT_BIG: [&[u16]; 10] = [
    ZERO_BIG, ONE_BIG, TWO_BIG, THREE_BIG, FOUR_BIG, FIVE_BIG, SIX_BIG, SEVEN_BIG, EIGHT_BIG,
    NINE_BIG,
];

pub static DIGIT_GREEN: [&[u16]; 11] = [
    ZERO_GREEN,
    ONE_GREEN,
    TWO_GREEN,
    THREE_GREEN,
    FOUR_GREEN,
    FIVE_GREEN,
    SIX_GREEN,
    SEVEN_GREEN,
    EIGHT_GREEN,
    NINE_GREEN,
    TMP_OFF,
];

pub static DIGIT_WHITE: [&[u16]; 10] = [
    ZERO_WHITE, ONE_WHITE, TWO_WHITE, THREE_WHITE, FOUR_WHITE, FIVE_WHITE, SIX_WHITE, SEVEN_WHITE, EIGHT_WHITE,
    NINE_WHITE,
];

pub static FIRE0: [&[u16]; 2] = [FIRE0_OFF, FIRE_0];
pub static FIRE90: [&[u16]; 2] = [FIRE90_OFF, FIRE_90];
pub static FIRE180: [&[u16]; 2] = [FIRE0_OFF, FIRE_180];
pub static WORDS: [&[u16]; 11] = [
    BEAR, PRED, SUSHCA, USTANOVKA, GRILL, ZAPEKANIE, CONVEKCIA, INTENSIV, STANDART, CULINAR, SVET,
];

pub fn check_images(display: &mut outs_spi<'_>, state: &mut UiState, packet: &[u8; 21]) {
    state.new_one_min = packet[1];
    state.new_dec_min = packet[2];
    state.new_one_h = packet[3];
    state.new_dec_h = packet[4];
    state.new_temp1 = packet[5];
    state.new_temp2 = packet[6];
    state.new_temp3 = packet[7];
    state.new_tempset1 = packet[8];
    state.new_tempset2 = packet[9];
    state.new_tempset3 = packet[10];
    state.new_set = packet[11];
    state.new_watch = packet[12] != 0;
    state.new_fire = packet[13] != 1;
    state.new_fire_90 = packet[14] != 0;
    state.new_fire_180 = packet[15] != 0;
    state.new_tmp_plt1 = packet[16];
    state.new_tmp_plt2 = packet[17];
    state.new_mode_2 = packet[18] != 0;
    state.error = packet[19];

    let sec = embassy_time::Instant::now().as_secs(); // получаем секунды

    // =====================================================================
    // 🎯 БЛОК ЗАЩИТЫ ОТ ПОМЕХ (Ограничиваем все индексы массивов)
    // =====================================================================
    if state.error > 7 {
        state.error = 0
    } // В массиве ERROR_MESSAGES всего 8 элементов (0-7) 
    if state.new_set > 10 {
        state.new_set = 0
    }; // В массивах картинок 11 элементов (0-10)
    // Защита цифр (чтобы не выйти за пределы массивов от 0 до 9)
    if state.new_temp1 > 9 {
        state.new_temp1 = 0;
    }
    if state.new_temp2 > 9 {
        state.new_temp2 = 0;
    }
    if state.new_temp3 > 9 {
        state.new_temp3 = 0;
    }

    if state.new_tempset1 > 9 {
        state.new_tempset1 = 0;
    }
    if state.new_tempset2 > 9 {
        state.new_tempset2 = 0;
    }
    if state.new_tempset3 > 9 {
        state.new_tempset3 = 0;
    }

    // Защита времени (минуты 0-59, часы 0-23)
    if state.new_one_min > 9 {
        state.new_one_min = 0;
    }
    if state.new_dec_min > 5 {
        state.new_dec_min = 0; // Минут не может быть больше 59
    }
    if state.new_one_h > 9 {
        state.new_one_h = 0;
    }
    if state.new_dec_h > 2 {
        state.new_dec_h = 0; // Часов не может быть больше 23
    }

let mut force_error_screen: bool = false;
let mut pass_start_tim2: bool = false;
    if (4..=7).contains(&state.error) { 
        // Фатальные ошибки - показываем всегда
        force_error_screen = true;
    } else if (1..=3).contains(&state.error) {
        // Нефатальные: цикл 90 секунд (60 сек норма + 30 сек ошибка)
        // Каждую минуту (с 0 по 60 сек) - норма, с 60 по 90 сек - ошибка
        if ((sec % 10) >= 5) {
            force_error_screen = true;
        }
    }

    // 2. ЛОГИКА ПЕРЕРИСОВКИ ПРИ ВОЗВРАТЕ
    // Если в прошлом цикле была Ошибка (1), а сейчас Норма (0)
    if state.last_force_state  && !force_error_screen {
        display.fill_screen(ILI9488_BLACK); // Чистим экран перед возвратом
        display.screen_first(state); // Рисуем сетку, рамки и статику основного экрана
        state.var_off = false; // Сбрасываем флаг Off, чтобы всё отрисовалось заново
        state.last_drawn_error = None;//сбрасываем флаг отрисовки ошибки
        state.old_watch = None; // Принуждаем систему обновить точки часов
    }
    state.last_force_state = force_error_screen; // Запоминаем текущее состояние для следующего цикла


// 2. Основная развилка отрисовки
	if state.error == 0 || !force_error_screen {
	if state.new_set > 10 {
	        return;} // Игнорируем некорректный пакет.
	if state.new_set != 0{      //Если новый 11 член массива массива не равен "0"
		pass_start_tim2 = false;
		if state.var_off { //Если быстро крутили и повар не стерся
			display.screen_first(state); //Рисуем начальный экран режимов
			state.var_off = false; //обнуляем флаг режима Off   cooler_0
		}
    }
}

//------------------------ Картинка и слово -----------------------------------------------------------------------------------------

display.draw_image_pos(ANIMALS[state.new_set as usize], ANIMAL_PLACE);// Изменяем картинку режима приготовления
display.draw_image_pos(WORDS[state.new_set as usize], WORD_PLACE);// Изменяем слово режима приготовления

//------------------------------ Часы -----------------------------------------------------------------------------------------------
display.draw_image_pos(DIGIT_WHITE[state.new_one_min as usize], ONE_MIN_PLACE);// Изменяем единицы минут
display.draw_image_pos(DIGIT_WHITE[state.new_dec_min as usize], DEC_MIN_PLACE);// Изменяем десятки минут
display.draw_image_pos(DIGIT_WHITE[state.new_one_h as usize], ONE_H_PLACE);// Изменяем единицы часов
display.draw_image_pos(DIGIT_WHITE[state.new_dec_h as usize], DEC_H_PLACE);// Изменяем десятки часов

//--------------------------- Текущая температура ------------------------------------------------------------------------------------

display.draw_image_pos(DIGIT_GREEN[state.new_temp1 as usize], TEMP_CURR_ONE_PLACE);// Изменяем единицы текущей температуры
display.draw_image_pos(DIGIT_GREEN[state.new_temp2 as usize], TEMP_CURR_TEN_PLACE);// Изменяем десятки текущей температуры
display.draw_image_pos(DIGIT_GREEN[state.new_temp3 as usize], TEMP_CURR_HUNDRED_PLACE);// Изменяем сотни текущей температуры

//--------------------------- Установленная температура ------------------------------------------------------------------------------
display.draw_image_pos(DIGIT_GREEN[state.new_tempset1 as usize], TEMP_SET_ONE_PLACE);// Изменяем единицы установленной температуры
display.draw_image_pos(DIGIT_GREEN[state.new_tempset2 as usize], TEMP_SET_TEN_PLACE);// Изменяем десятки установленной температуры
display.draw_image_pos(DIGIT_GREEN[state.new_tempset3 as usize], TEMP_SET_HUNDRED_PLACE);// Изменяем сотни установленной температуры

//---------------- Включаем или выключаем точки в часах --------------------------------
		// if state.new_watch != state.old_watch{
		// 	count_watch(new_watch); //Включаем точки на часах
		// 	old_watch = new_watch;
		// }

}