use alloc::rc::Rc;
use slint::platform::{Platform, software_renderer::MinimalSoftwareWindow};
use embassy_time::Instant;

pub struct OxymonStm {
  pub window: Rc<MinimalSoftwareWindow>
}

impl OxymonStm {
  pub fn new(window: Rc<MinimalSoftwareWindow>) -> Self {
    Self { window }
  }
}

impl Platform for OxymonStm {
  fn create_window_adapter(
    &self,
  ) -> Result<Rc<dyn slint::platform::WindowAdapter>, slint::PlatformError> {
    Ok(self.window.clone())
  }
  fn duration_since_start(&self) -> core::time::Duration {
    Instant::now().duration_since(Instant::from_secs(0)).into()
  }
}
