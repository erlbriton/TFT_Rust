use crate::images_content::*;
use crate::init::consts::*;
use crate::init::fonts::FONT_11X18;
use crate::init::functions_tft9488::*;
use crate::init::spi_init::outs_spi;
use embassy_time::{Duration, Instant};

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
    pub new_watch: bool, // Точки в часах
    pub new_fire: bool,
    pub new_fire_90: bool,
    pub new_fire_180: bool,
    pub new_tmp_plt1: u8,
    pub new_tmp_plt2: u8,
    pub new_mode_2: bool, // Рамка вокруг часов
    pub error: u8,
    pub last_force_state: bool, // Храним предыдущее состояние (0-норма, 1-ошибка)
    pub last_drawn_error: Option<u8>, // Храним, что нарисовали в прошлый раз
    pub var_off: bool,
    pub old_watch: Option<bool>,
    // pub old_fire: bool,
    // pub old_fire_90: bool,
    //  pub old_fire_180: bool,
    pub turn_off_deadline: Option<Instant>,
    pub dots_blinking: bool,
    pub cooler_frame: bool,
    pub cooler_on: bool,
    pub dots_visible: bool,    // Видимость точек
    pub dots_tick_divider: u8, // 0..1, считает тики для точек
    pub old_mode_2: bool,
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
    ZERO_WHITE,
    ONE_WHITE,
    TWO_WHITE,
    THREE_WHITE,
    FOUR_WHITE,
    FIVE_WHITE,
    SIX_WHITE,
    SEVEN_WHITE,
    EIGHT_WHITE,
    NINE_WHITE,
];

pub static FIRE0: [&[u16]; 2] = [FIRE0_OFF, FIRE_0];
pub static FIRE90: [&[u16]; 2] = [FIRE90_OFF, FIRE_90];
pub static FIRE180: [&[u16]; 2] = [FIRE0_OFF, FIRE_180];
pub static WORDS: [&[u16]; 11] = [
    BEAR,
    PRED,
    SUSHCA,
    TEMPERATURE,
    GRILL,
    ZAPEKANIE,
    CONVEKCIA,
    INTENSIV,
    STANDART,
    CULINAR,
    SVET,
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
    state.new_fire = packet[13] != 0;
    state.new_fire_90 = packet[14] != 0;
    state.new_fire_180 = packet[15] != 0;
    state.new_tmp_plt1 = packet[16];
    state.new_tmp_plt2 = packet[17];
    state.new_mode_2 = packet[18] != 0;
    state.error = packet[19];

    pub static ERROR_MESSAGES: [&str; 8] = [
        "",
        "ОБНАРУЖЕН ОБРЫВ НИЖНЕГО ТЭНА",
        "ОБНАРУЖЕН ОБРЫВ ВЕРХНЕГО ТЭНА",
        "ОБНАРУЖЕН ОБРЫВ БОКОВОГО ТЭНА",
        "ОБНАРУЖЕНА АВАРИЯ НИЖНЕГО ТЭНА",
        "ОБНАРУЖЕНА АВАРИЯ ВЕРХНЕГО ТЭНА",
        "ОБНАРУЖЕНА АВАРИЯ БОКОВОГО ТЭНА",
        "ОБНАРУЖЕНО ВКЛЮЧЕНИЕ ВСЕХ ТЭНОВ",
    ];

    let sec = Instant::now().as_secs();

    // =====================================================================
    // БЛОК ЗАЩИТЫ ОТ ПОМЕХ (Ограничиваем все индексы массивов)
    // =====================================================================
    if state.error > 7 {
        state.error = 0;
    }
    if state.new_set > 10 {
        state.new_set = 0;
    }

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
        state.new_dec_min = 0;
    }
    if state.new_one_h > 9 {
        state.new_one_h = 0;
    }
    if state.new_dec_h > 2 {
        state.new_dec_h = 0;
    }

    let mut force_error_screen: bool = false;

    if (4..=7).contains(&state.error) {
        // Фатальные ошибки — показываем всегда
        force_error_screen = true;
    } else if (1..=3).contains(&state.error) {
        // Нефатальные: цикл 90 секунд (60 сек норма + 30 сек ошибка)
        if (sec % 10) >= 5 {
            force_error_screen = true;
        }
    }

    // ЛОГИКА ПЕРЕРИСОВКИ ПРИ ВОЗВРАТЕ
    if state.last_force_state && !force_error_screen {
        display.fill_screen(ILI9488_BLACK);
        display.screen_first(state);
        state.var_off = false;
        state.last_drawn_error = None;
        state.old_watch = None;
    }
    state.last_force_state = force_error_screen;

    // Основная развилка отрисовки
    if state.error == 0 || !force_error_screen {
        if state.new_set != 0 {
            state.turn_off_deadline = None; // отменяем ожидание Off

            if state.var_off {
                display.screen_first(state);
                state.var_off = false;
            }

            // Картинка и слово
            display.draw_image_pos(ANIMALS[state.new_set as usize], ANIMAL_PLACE);
            display.draw_image_pos(WORDS[state.new_set as usize], WORD_PLACE);

            // Часы
            display.draw_image_pos(DIGIT_WHITE[state.new_one_min as usize], ONE_MIN_PLACE);
            display.draw_image_pos(DIGIT_WHITE[state.new_dec_min as usize], DEC_MIN_PLACE);
            display.draw_image_pos(DIGIT_WHITE[state.new_one_h as usize], ONE_H_PLACE);
            display.draw_image_pos(DIGIT_WHITE[state.new_dec_h as usize], DEC_H_PLACE);

            // Текущая температура
            display.draw_image_pos(DIGIT_GREEN[state.new_temp1 as usize], TEMP_CURR_ONE_PLACE);
            display.draw_image_pos(DIGIT_GREEN[state.new_temp2 as usize], TEMP_CURR_TEN_PLACE);
            display.draw_image_pos(
                DIGIT_GREEN[state.new_temp3 as usize],
                TEMP_CURR_HUNDRED_PLACE,
            );

            // Установленная температура
            display.draw_image_pos(DIGIT_GREEN[state.new_tempset1 as usize], TEMP_SET_ONE_PLACE);
            display.draw_image_pos(DIGIT_GREEN[state.new_tempset2 as usize], TEMP_SET_TEN_PLACE);
            display.draw_image_pos(
                DIGIT_GREEN[state.new_tempset3 as usize],
                TEMP_SET_HUNDRED_PLACE,
            );

            // Кулер: включение/выключение по режиму
            let want_cooler = matches!(state.new_set, 1 | 2 | 6 | 7 | 9);
            if state.cooler_on != want_cooler {
                state.cooler_on = want_cooler;
                if !want_cooler {
                    state.cooler_frame = false;
                    display.draw_image_pos(COOLER[0], COOLER_0_PLACE);
                }
            }

            // Точки в часах
            if state.old_watch != Some(state.new_watch) {
                display.count_watch(state, state.new_watch);
                state.old_watch = Some(state.new_watch);
            }

            // Огонь
            display.draw_image_pos(FIRE0[state.new_fire as usize], FIRE_0_PLACE);
            display.draw_image_pos(FIRE90[state.new_fire_90 as usize], FIRE_90_PLACE);
            display.draw_image_pos(FIRE180[state.new_fire_180 as usize], FIRE_180_PLACE);

            //Рамка на часах при установке времени
            if state.new_mode_2 != state.old_mode_2 {
                display.count_mode_2(state.new_mode_2);
                state.old_mode_2 = state.new_mode_2;
            }
        } else {
            // new_set == 0: Off
            state.cooler_on = false;
            state.cooler_frame = false;

            if !state.var_off && state.turn_off_deadline.is_none() {
                state.turn_off_deadline = Some(Instant::now() + Duration::from_secs(10));
            } else if state.var_off {
                display.draw_turn_off(state);
            }
        }
    } else {
        if state.last_drawn_error != Some(state.error) {
            display.fill_screen(ILI9488_BLACK);
            state.dots_blinking = false;
            state.dots_tick_divider = 0;
            state.dots_visible = false;
            state.old_watch = None;
            state.cooler_on = false;
            state.cooler_frame = false;

            display.fill_rect(0, 3, 465, 2, ILI9488_CYAN); // горизонт
            display.fill_rect(0, 151, 465, 2, ILI9488_CYAN); // горизонт
            display.fill_rect(0, 5, 2, 148, ILI9488_CYAN); // вертикаль
            display.fill_rect(463, 5, 2, 148, ILI9488_CYAN); // вертикаль

            display.draw_image_pos(VNIMANIE, VNIMANIE_PLACE);

            display.write_string(
                80,
                60,
                ERROR_MESSAGES[state.error as usize],
                FONT_11X18,
                ILI9488_WHITE,
                ILI9488_BLACK,
            );

            state.last_drawn_error = Some(state.error);
        }
    }
}

pub fn on_tick(display: &mut outs_spi<'_>, state: &mut UiState) {
    if let Some(deadline) = state.turn_off_deadline {
        if Instant::now() >= deadline {
            state.turn_off_deadline = None;
            display.draw_turn_off(state);
            state.var_off = true;
        }
    }

    // Мигание точек
    if state.dots_blinking {
        state.dots_tick_divider += 1;
        if state.dots_tick_divider >= 2 {
            state.dots_tick_divider = 0;
            state.dots_visible = !state.dots_visible;
            if state.dots_visible {
                display.draw_image_pos(DOTS, DOTS_PLACE);
            } else {
                display.draw_image_pos(DOTS_OFF, DOTS_PLACE);
            }
        }
    }

    // Вращение кулера
    if state.cooler_on {
        state.cooler_frame = !state.cooler_frame;
        display.draw_image_pos(COOLER[state.cooler_frame as usize], COOLER_0_PLACE);
    }
}
