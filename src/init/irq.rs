// use embassy_stm32::interrupt;
// use embassy_stm32::pac;

// #[interrupt]
// fn TIM2() {
//     let regs = pac::TIM2;
//     regs.sr().modify(|w| w.set_uif(false));
//     let _ = regs.sr().read(); // барьер записи перед выходом из ISR
// }

// fn TIM4() {
//     let regs = pac::TIM4;
//     regs.sr().modify(|w| w.set_uif(false));
//    let _ = regs.sr().read(); // барьер записи перед выходом из ISR
// }

// fn TIM5() {
//     let regs = pac::TIM5;
//     regs.sr().modify(|w| w.set_uif(false));
//    let _ = regs.sr().read(); // барьер записи перед выходом из ISR
// }