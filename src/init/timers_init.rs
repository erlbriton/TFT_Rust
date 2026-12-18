use cortex_m::peripheral::NVIC; // Контроллер вложенных векторных прерываний ядра Cortex-M
use embassy_stm32::Peri; // Владеющий дескриптор периферии с временем жизни 'static
use embassy_stm32::interrupt; // Таблица векторов прерываний (TIM2, TIM4 и др.)
use embassy_stm32::peripherals::TIM2; // Тип периферии TIM2 (32-битный таймер общего назначения)
use embassy_stm32::peripherals::TIM4; // Тип периферии TIM4 (16-битный таймер общего назначения)
use embassy_stm32::peripherals::TIM5; // Тип периферии TIM4 (16-битный таймер общего назначения)
use embassy_stm32::timer::low_level::MasterMode;
use embassy_stm32::timer::low_level::Timer; // Низкоуровневая обёртка таймера из embassy-stm32 // Режимы мастера (MMS) для сигнала TRGO

pub fn init_tim2(tim2: Peri<'static, TIM2>) -> Timer<'static, TIM2> {
    let mut timer = Timer::new(tim2); // Создаём объект таймера и включаем его тактирование

    timer.set_autoreload_preload(false); // Отключаем буферизацию ARR (ARPE = 0): запись в ARR действует сразу

    let regs = timer.regs_gp32(); // Берём доступ к 32-битным регистрам TIM2
    regs.psc().write_value(33_599); // Делитель тактовой частоты: делим входную частоту на (33599 + 1) = 33600
    regs.arr().write_value(6_000); // Предел счёта (автоперезагрузка) для генерации события обновления
    timer.set_master_mode(MasterMode::RESET); // На TRGO (CR2.MMS) подаём сигнал Reset (аналог TIM_TRGO_RESET)
    regs.egr().write(|w| w.set_ug(true)); // Принудительно генерируем Update Event (UG): применяем PSC/ARR к теневым регистрам
    timer.enable_update_interrupt(true); // Разрешаем прерывание по обновлению (DIER.UIE = 1)
    unsafe {
        NVIC::unmask(interrupt::TIM2); // Разрешаем вектор TIM2 в NVIC (unsafe из-за глобального состояния IRQ)
    }

    timer // Возвращаем таймер, чтобы он не дропнулся и сохранил конфигурацию
}

pub fn init_tim4(tim4: Peri<'static, TIM4>) -> Timer<'static, TIM4> {
    // Создаём низкоуровневую обёртку над 16-битным таймером TIM4
    let mut timer = Timer::new(tim4);

    // Отключаем предзагрузку ARR (аналог TIM_AUTORELOAD_PRELOAD_DISABLE)
    timer.set_autoreload_preload(false);

    // Берём блок регистров общего назначения (16-битный вариант для TIM4)
    let regs = timer.regs_gp16();
    // Задаём предделитель частоты (PSC)
    regs.psc().write_value(33_599);
    // Задаём период счёта (ARR) через регистровый доступ
    regs.arr().write(|w| w.set_arr(1249));
    // Выбираем событие обновления (UEV) в качестве триггера TRGO
    timer.set_master_mode(MasterMode::UPDATE);
    // Принудительно обновляем теневые регистры PSC/ARR/CR1 (взводит флаг UIF)
    regs.egr().write(|w| w.set_ug(true));
    // Сбрасываем UIF до включения NVIC, чтобы не уйти в обработчик сразу после unmask
    regs.sr().modify(|w| w.set_uif(false));
    // Разрешаем прерывание по обновлению (UIE)
    timer.enable_update_interrupt(true);
    unsafe {
        // Разрешаем вектор прерывания TIM4 в контроллере NVIC
        NVIC::unmask(interrupt::TIM4);
    }

    timer
}



pub fn init_tim5(tim5: Peri<'static, TIM5>) -> Timer<'static, TIM5> {
    // Создаём низкоуровневую обёртку над 32-битным таймером TIM5
    let mut timer = Timer::new(tim5);

    // Отключаем предзагрузку ARR (аналог TIM_AUTORELOAD_PRELOAD_DISABLE)
    timer.set_autoreload_preload(false);

    // Берём блок регистров общего назначения (32-битный вариант для TIM5)
    let regs = timer.regs_gp32();
    // Задаём предделитель частоты (PSC)
    regs.psc().write_value(33_599);
    // У 32-битного regs_gp32() регистр ARR принимает сырое значение через write_value
    regs.arr().write_value(6_000);
    // Оставляем режим ведомого/ведущего сброса (RESET) для TRGO
    timer.set_master_mode(MasterMode::RESET);
    // Принудительно копируем PSC/ARR в теневые регистры (взводит UIF)
    regs.egr().write(|w| w.set_ug(true));
    // Очищаем UIF до unmask, чтобы избежать ложного входа в прерывание при старте
    regs.sr().modify(|w| w.set_uif(false));
    // Разрешаем прерывание по обновлению (UIE)
    timer.enable_update_interrupt(true);
    unsafe {
        // Разрешаем вектор прерывания TIM5 в контроллере NVIC
        NVIC::unmask(interrupt::TIM5);
    }

    timer
}



