use crate::init::spi_init::outs_spi;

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
    pub new_watch: u8, //Точки в часах
    pub new_fire: u8,
    pub new_fire_90: u8,
    pub new_fire_180: u8,
    pub new_tmp_plt1: u8,
    pub new_tmp_plt2: u8,
    pub new_mode_2: u8, //Рамка вокруг часов
    pub error: u8,
    pub last_force_state: u8,
    pub last_drawn_error: u8,
}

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
    state.new_watch = packet[12];
    state.new_fire = packet[13];
    state.new_fire_90 = packet[14];
    state.new_fire_180 = packet[15];
    state.new_tmp_plt1 = packet[16];
    state.new_tmp_plt2 = packet[17];
    state.new_mode_2 = packet[18];
    state.error = packet[19];


    // =====================================================================
    // 🎯 БЛОК ЗАЩИТЫ ОТ ПОМЕХ (Ограничиваем все индексы массивов)
    // =====================================================================
    if state.error > 7 {
        state.error = 0
    }; // В массиве error_msgs всего 8 элементов (0-7) 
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


}
