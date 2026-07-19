use embassy_stm32::gpio::Input;
use embassy_time::Timer;

use crate::{AppState, CURRENT_UI_STATE, UI_CHANNEL};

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
pub async fn button_task(button: Input<'static>) {
  let mut was_pressed = false;

  loop {
    let pressed = button.is_low();

    if pressed && !was_pressed {
      let current_state =
        index_to_state(CURRENT_UI_STATE.load(core::sync::atomic::Ordering::SeqCst));
      let next_state = next_state(current_state);

      if next_state != AppState::SplashScreen {
        CURRENT_UI_STATE.store(next_state as usize, core::sync::atomic::Ordering::SeqCst);
        UI_CHANNEL.send(next_state).await;
      }
    }

    was_pressed = pressed;
    Timer::after_millis(50).await;
  }
}
