#![no_std]
#![no_main]

extern crate alloc;

use {defmt_rtt as _, panic_probe as _};

use alloc::{boxed::Box};
use core::sync::atomic::{AtomicU8, Ordering};
use embassy_executor::Spawner;
use embassy_sync::{blocking_mutex::raw::CriticalSectionRawMutex, channel::Channel};
use embassy_time::Timer;
use slint::platform::software_renderer::MinimalSoftwareWindow;

use crate::drivers::button::button_task;

use crate::drivers::{
  fmc,
  ltdc::{self, DISPLAY_HEIGHT, DISPLAY_WIDTH},
  peripherals,
};

use crate::slint_backend::OxymonStm;

mod drivers;
mod slint_backend;

slint::include_modules!();

static UI_CHANNEL: Channel<CriticalSectionRawMutex, AppState, 8> = Channel::new();
static CURRENT_UI_STATE: AtomicU8 = AtomicU8::new(AppState::SplashScreen as u8);

#[embassy_executor::main]
async fn main(spawner: Spawner) {
  peripherals::init();
  fmc::init();

  let mut ltdc = ltdc::LtdcPeripheral::new();
  if ltdc.init().await.is_err() {
    defmt::error!("Failed to initialize LTDC");
  }

  let window = MinimalSoftwareWindow::new(
    slint::platform::software_renderer::RepaintBufferType::SwappedBuffers,
  );
  slint::platform::set_platform(Box::new(OxymonStm::new(window.clone()))).unwrap();

  let oxymon_ui = MainWindow::new().unwrap();

  window.set_size(slint::PhysicalSize::new(
    DISPLAY_WIDTH as u32,
    DISPLAY_HEIGHT as u32,
  ));

  spawner.spawn(ui_task(oxymon_ui).unwrap());
  spawner.spawn(button_task().unwrap());
  spawner.spawn(measurement_task().unwrap());

  loop {
    slint::platform::update_timers_and_animations();

    let is_dirty = window.draw_if_needed(|renderer| {
      renderer.render(ltdc.get_active_buffer(), DISPLAY_WIDTH);
    });

    if is_dirty {
      if ltdc.swap_buffers().await.is_err() {
        defmt::error!("Failed to swap buffers");
      }
    } else {
      Timer::after_millis(10).await;
    }
  }
}

#[embassy_executor::task]
async fn measurement_task() {
  // TODO: Initialize SpO2 sensor and start measurement and switch to measurement screen after 5 seconds
  Timer::after(embassy_time::Duration::from_secs(5)).await;
  CURRENT_UI_STATE.store(AppState::MeasurementScreen as u8, Ordering::SeqCst);
  UI_CHANNEL.send(AppState::MeasurementScreen).await;
}

#[embassy_executor::task]
async fn ui_task(oxymon_ui: MainWindow) {
  loop {
    let state = UI_CHANNEL.receive().await;
    oxymon_ui.set_state(state);
  }
}
