use embassy_stm32::dma::{self};
use embassy_stm32::ltdc::{self, Ltdc, LtdcConfiguration, LtdcLayerConfig};
use embassy_stm32::{Peripherals, bind_interrupts, peripherals};
use grounded::uninit::GroundedArrayCell;
use slint::platform::software_renderer::{self, Rgb565Pixel};

#[cfg(not(feature = "emulator"))]
use {
  embassy_stm32::mode::Async,
  embassy_stm32::spi::{self, mode::Master},
  embassy_sync::blocking_mutex::raw::NoopRawMutex,
  embassy_sync::mutex::Mutex,
};

pub const DISPLAY_WIDTH: usize = 240;
pub const DISPLAY_HEIGHT: usize = 320;
const BUFFER_SIZE: usize = DISPLAY_HEIGHT * DISPLAY_WIDTH;

type TargetPixelType = software_renderer::Rgb565Pixel;

#[unsafe(link_section = ".frame_buffer")]
pub static mut FB1: GroundedArrayCell<TargetPixelType, BUFFER_SIZE> = GroundedArrayCell::uninit();

#[unsafe(link_section = ".frame_buffer")]
pub static mut FB2: GroundedArrayCell<TargetPixelType, BUFFER_SIZE> = GroundedArrayCell::uninit();

bind_interrupts!(
    struct Irqs {
        LTDC => ltdc::InterruptHandler<peripherals::LTDC>;
        DMA2_STREAM4 => dma::InterruptHandler<peripherals::DMA2_CH4>;
    }
);

pub struct LtdcPeripheral {
  work_buffer: &'static mut [TargetPixelType],
  display_buffer: &'static mut [TargetPixelType],
  ltdc: Option<Ltdc<'static, peripherals::LTDC, ltdc::Rgb565>>,
}

impl LtdcPeripheral {
  pub fn new() -> Self {
    let (work_buffer, display_buffer): (&'static mut [TargetPixelType], &'static mut [TargetPixelType]) = unsafe {
      let work_buffer_cell = &mut *core::ptr::addr_of_mut!(FB1);
      let display_buffer_cell = &mut *core::ptr::addr_of_mut!(FB2);

      work_buffer_cell.initialize_all_copied(Rgb565Pixel(0));
      display_buffer_cell.initialize_all_copied(Rgb565Pixel(0));

      (
        work_buffer_cell.get_subslice_mut_unchecked(0, BUFFER_SIZE),
        display_buffer_cell.get_subslice_mut_unchecked(0, BUFFER_SIZE),
      )
    };

    Self {
      work_buffer,
      display_buffer,
      ltdc: None,
    }
  }

  pub async fn init(&mut self) -> Result<(), &'static str> {
    let peripherals = unsafe { Peripherals::steal() };

    #[cfg(not(feature = "emulator"))]
    {
      use super::ili9341::ILI9341;
      use embassy_embedded_hal::shared_bus::asynch::spi::SpiDevice;
      use embassy_stm32::gpio::Output;
      use embassy_stm32::time::Hertz;
      use embassy_time::Delay;
      let cs = Output::new(
        peripherals.PC2,
        embassy_stm32::gpio::Level::High,
        embassy_stm32::gpio::Speed::VeryHigh,
      );

      let mut dc = Output::new(
        peripherals.PD13,
        embassy_stm32::gpio::Level::High,
        embassy_stm32::gpio::Speed::VeryHigh,
      );

      let mut spi_cfg = spi::Config::default();
      spi_cfg.frequency = Hertz::mhz(10);
      spi_cfg.mode = spi::MODE_0;

      let lcd_spi = spi::Spi::new_txonly(
        peripherals.SPI5,
        peripherals.PF7,
        peripherals.PF9,
        peripherals.DMA2_CH4,
        Irqs,
        spi_cfg,
      );

      let lcd_spi_bus: Mutex<NoopRawMutex, spi::Spi<'_, Async, Master>> = Mutex::new(lcd_spi);

      // Wrap it with the adapter
      let mut spi_device = SpiDevice::new(&lcd_spi_bus, cs);
      let mut delay = Delay;

      ILI9341::init(&mut spi_device, &mut delay, &mut dc).await;
    }

    self.ltdc = Option::Some(Ltdc::<_, ltdc::Rgb565>::new_with_pins(
      peripherals.LTDC,
      Irqs,
      peripherals.PG7,
      peripherals.PC6,
      peripherals.PA4,
      peripherals.PF10,
      peripherals.PG11,
      peripherals.PG12,
      peripherals.PA3,
      peripherals.PB8,
      peripherals.PB9,
      peripherals.PA6,
      peripherals.PG10,
      peripherals.PB10,
      peripherals.PB11,
      peripherals.PC7,
      peripherals.PD3,
      peripherals.PB0,
      peripherals.PA11,
      peripherals.PA12,
      peripherals.PB1,
      peripherals.PG6,
    ));

    let ltdc = self.ltdc.as_mut().ok_or("Failed to initialize LTDC peripheral")?;

    ltdc.init(&LtdcConfiguration {
      active_width: DISPLAY_WIDTH as u16,
      active_height: DISPLAY_HEIGHT as u16,
      h_back_porch: 20,
      h_front_porch: 10,
      v_back_porch: 2,
      v_front_porch: 4,
      h_sync: 10,
      v_sync: 2,
      h_sync_polarity: ltdc::PolarityActive::ActiveLow,
      v_sync_polarity: ltdc::PolarityActive::ActiveLow,
      data_enable_polarity: ltdc::PolarityActive::ActiveLow,
      pixel_clock_polarity: ltdc::PolarityEdge::FallingEdge,
    });

    ltdc.init_layer(
      &LtdcLayerConfig {
        layer: ltdc::LtdcLayer::Layer1,
        pixel_format: ltdc::PixelFormat::Rgb565,
        window_x0: 0,
        window_x1: DISPLAY_WIDTH as u16,
        window_y0: 0,
        window_y1: DISPLAY_HEIGHT as u16,
      },
      None,
    );

    ltdc
      .set_buffer(
        ltdc::LtdcLayer::Layer1,
        self.display_buffer.as_ptr() as *const _,
      )
      .await
      .map_err(|_| "Failed to set buffer")?;

    ltdc.enable();

    Ok(())
  }

  pub fn get_active_buffer(&mut self) -> &mut [TargetPixelType] {
    self.work_buffer
  }

  pub async fn swap_buffers(&mut self) -> Result<(), &'static str> {
    self
      .ltdc
      .as_mut()
      .ok_or("LTDC not initialized")?
      .set_buffer(
        ltdc::LtdcLayer::Layer1,
        self.work_buffer.as_ptr() as *const _,
      )
      .await
      .map_err(|_| "Failed to swap buffers")?;

    core::mem::swap(&mut self.work_buffer, &mut self.display_buffer);
    Ok(())
  }
}
