use embassy_stm32::exti::{self, ExtiInput};
use embassy_stm32::gpio::Pull;
use embassy_stm32::{Peripherals, bind_interrupts, interrupt};

use crate::{AppState, CURRENT_UI_STATE, UI_CHANNEL};

bind_interrupts!(
    struct Irqs {
        EXTI0 => exti::InterruptHandler<interrupt::typelevel::EXTI0>;
    }
);

fn index_to_state(index: usize) -> AppState {
  match index {
    0 => AppState::SplashScreen,
    1 => AppState::MeasurementScreen,
    2 => AppState::Bpm,
    3 => AppState::Oxygenation,
    4 => AppState::Temperature,
    _ => AppState::OxygenationGraph,
  }
}

fn next_state(state: AppState) -> AppState {
  match state {
    AppState::SplashScreen => AppState::SplashScreen,
    AppState::MeasurementScreen => AppState::Bpm,
    AppState::Bpm => AppState::Oxygenation,
    AppState::Oxygenation => AppState::Temperature,
    AppState::Temperature => AppState::OxygenationGraph,
    AppState::OxygenationGraph => AppState::MeasurementScreen,
  }
}

#[embassy_executor::task]
pub async fn button_task() {
  let peripherals = unsafe { Peripherals::steal() };

  let mut button = ExtiInput::new(peripherals.PA0, peripherals.EXTI0, Pull::Up, Irqs);

  loop {
    button.wait_for_rising_edge().await;

    let current_state = index_to_state(CURRENT_UI_STATE.load(core::sync::atomic::Ordering::SeqCst));
    let next_state = next_state(current_state);

    if next_state != AppState::SplashScreen {
      CURRENT_UI_STATE.store(next_state as usize, core::sync::atomic::Ordering::SeqCst);
      UI_CHANNEL.send(next_state).await;
    }
  }
}
