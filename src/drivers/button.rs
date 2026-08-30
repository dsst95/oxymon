use embassy_stm32::exti::{self, ExtiInput};
use embassy_stm32::gpio::Pull;
use embassy_stm32::{Peripherals, bind_interrupts, interrupt};
use embassy_time::Timer;

use crate::{AppState, UI_CHANNEL, CURRENT_UI_STATE};

const DEBOUNCE_MS: u64 = 20; // Debounce time in milliseconds

bind_interrupts!(
    struct Irqs {
        EXTI0 => exti::InterruptHandler<interrupt::typelevel::EXTI0>;
    }
);

fn index_to_state(index: u8) -> AppState {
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

    // Debounce: wait for button to stabilize
    Timer::after_millis(DEBOUNCE_MS).await;

    // Double-check button is still pressed (optional, for extra safety)
    if button.is_high() {
      let current_state = index_to_state(CURRENT_UI_STATE.load(core::sync::atomic::Ordering::SeqCst));

      let new_state = next_state(current_state);

      if new_state != AppState::SplashScreen {
        CURRENT_UI_STATE.store(new_state as u8, core::sync::atomic::Ordering::SeqCst);
        UI_CHANNEL.send(new_state).await;
      }

      // Wait for button release before allowing next press
      button.wait_for_falling_edge().await;
      Timer::after_millis(DEBOUNCE_MS).await;
    }
  }
}
