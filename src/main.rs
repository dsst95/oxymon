#![no_std]
#![no_main]

extern crate alloc;

use {defmt_rtt as _, panic_probe as _};

use alloc::boxed::Box;
use embassy_executor::Spawner;
use slint::platform::software_renderer::MinimalSoftwareWindow;

use crate::drivers::{
  fmc,
  ltdc::{self, DISPLAY_HEIGHT, DISPLAY_WIDTH},
  peripherals,
};

use crate::slint_backend::OxymonStm;

mod drivers;
mod slint_backend;

slint::include_modules!();

#[embassy_executor::main]
async fn main(_spawner: Spawner) {
  peripherals::init();
  fmc::init();

  let mut ltdc = ltdc::LtdcPeripheral::new();
  ltdc = ltdc.init().await;

  let window = MinimalSoftwareWindow::new(
    slint::platform::software_renderer::RepaintBufferType::SwappedBuffers,
  );
  slint::platform::set_platform(Box::new(OxymonStm::new(window.clone()))).unwrap();

  let _oxymon_ui = MainWindow::new();

  window.set_size(slint::PhysicalSize::new(
    DISPLAY_WIDTH as u32,
    DISPLAY_HEIGHT as u32,
  ));

  slint::platform::update_timers_and_animations();

  let mut work_buffer = ltdc.fb1;
  let mut display_buffer = ltdc.fb2;

  loop {
    window.draw_if_needed(|renderer| {
      // TODO: wait for swap

      renderer.render(work_buffer, DISPLAY_WIDTH);

      // // TODO swap buffer

      core::mem::swap(&mut work_buffer, &mut display_buffer);
    });
  }
}
