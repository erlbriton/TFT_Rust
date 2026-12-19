use core::cell::RefCell; // Внутренняя изменяемость: позволяет менять массив внутри иммутабельной ссылки (нужно для RefCell в Mutex).
use core::sync::atomic::{AtomicBool, Ordering}; // Атомарный флаг готовности пакета и порядок памяти для безопасного обмена между задачей и циклом.
use embassy_stm32::mode::Async; // Режим асинхронного драйвера STM32 (работа с DMA и прерываниями).
use embassy_stm32::usart::UartRx; // Приёмная половина USART1 из embassy-stm32.
use embassy_sync::blocking_mutex::raw::CriticalSectionRawMutex; // Тип блокировки: отключает прерывания на время короткого копирования.
use embassy_sync::blocking_mutex::Mutex; // Блокирующий мьютекс из embassy-sync (безопасен для no_std и ISR/задач).

pub const PACKET_SIZE: usize = 21; // Длина валидного пакета в байтах (индексы 0..20, видно из main.c).
const MARKER: u8 = 151; // Маркер начала и конца пакета (0x97).

static DATA_READY: AtomicBool = AtomicBool::new(false); // Флаг «в VALID_PACKET лежит новый необработанный пакет» (аналог data_ready_flag).
static VALID_PACKET: Mutex<CriticalSectionRawMutex, RefCell<[u8; PACKET_SIZE]>> = // Общий буфер последнего валидного пакета под защитой критической секции.
    Mutex::new(RefCell::new([0u8; PACKET_SIZE])); // Инициализируем буфер нулями при старте.

#[embassy_executor::task] // Макрос Embassy: превращает async-функцию в задачу, которую можно заспавнить через spawner.spawn().
pub async fn uart1_rx_task(mut uart1_rx: UartRx<'static, Async>) { // Задача приёма; владеет приёмником USART1 на всё время работы ('static).
    let mut rx_buf = [0u8; 64]; // Временный DMA-буфер приёма (с запасом больше 21 байта).
defmt::info!("uart1_rx_task alive");

    loop { // Бесконечный цикл: после каждого кадра/ошибки вооружаем приём заново.
        match uart1_rx.read_until_idle(&mut rx_buf).await { // Ждём пакет по DMA до линии IDLE (или заполнения rx_buf).
            Ok(len) => { // Фиксируем факт возврата из DMA/IDLE и длину кадра.
                defmt::warn!("rx ok len={}", len); // Логируем длину принятого кадра.
                if len >= PACKET_SIZE { // Принято не меньше 21 байта — можно проверять границы.
                    let frame = &rx_buf[..PACKET_SIZE]; // Берём первые 21 байт принятого кадра.
                    if frame[0] == MARKER && frame[20] == MARKER { // Проверяем маркеры 151 на обоих концах (как в старом C-коде).
                        VALID_PACKET.lock(|cell| { // Входим в критическую секцию для безопасной записи в общий буфер.
                            cell.borrow_mut().copy_from_slice(frame); // Копируем валидный кадр в VALID_PACKET.
                        }); // Критическая секция закрыта.
                        DATA_READY.store(true, Ordering::Release); // Выставляем флаг готовности после записи буфера (Release гарантирует видимость данных).
                    } // Битый по маркерам кадр игнорируем — старый валидный пакет остаётся нетронутым.
                } // Конец проверки длины.
            } // Конец ветки Ok.
            Err(e) => { // Ошибка линии (ORE/FE и т.д.) — логируем и перезапускаем цикл чтения.
                defmt::warn!("rx err={:?}", defmt::Debug2Format(&e)); // Логируем причину ошибки приёма.
            } // Конец ветки Err.
        } // Конец match.
    } // Следующая итерация loop.
} // Конец задачи.

pub fn take_valid_packet(out: &mut [u8; PACKET_SIZE]) -> bool { // Забирает новый пакет для основного цикла; возвращает true, если он был.
    if !DATA_READY.swap(false, Ordering::AcqRel) { // Атомарно читаем флаг и сбрасываем в false; если нового пакета не было — выходим.
        return false; // Новых данных нет, отрисовка не нужна.
    } // Флаг сброшен, значит этот поток «забронировал» забор пакета.

    VALID_PACKET.lock(|cell| { // Короткая критическая секция на чтение готового массива.
        out.copy_from_slice(&*cell.borrow()); // Разыменовываем Ref<[u8; 21]> в срез и копируем пакет в буфер вызывающего кода.
    }); // Критическая секция закрыта.
    true // Сообщаем основному циклу, что в out записан свежий валидный пакет.
} // Конец take_valid_packet.
