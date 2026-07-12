use core::{mem::MaybeUninit, ptr::addr_of_mut};
use embassy_stm32::dma::{self};
use embassy_stm32::ltdc::{self, Ltdc, LtdcConfiguration, LtdcLayerConfig};
use embassy_stm32::{Peripherals, bind_interrupts, peripherals};
use slint::platform::software_renderer;
use static_cell::StaticCell;

#[cfg(not(feature = "emulator"))]
use {
  embassy_stm32::mode::Async,
  embassy_stm32::spi::{self, mode::Master},
  embassy_sync::blocking_mutex::raw::NoopRawMutex,
  embassy_sync::mutex::Mutex,
};

// Display is rotated to landscape, use 320x240 (width x height)
pub const DISPLAY_WIDTH: usize = 320;
pub const DISPLAY_HEIGHT: usize = 240;

type TargetPixelType = software_renderer::Rgb565Pixel;

#[unsafe(link_section = ".frame_buffer")]
pub static FB1: StaticCell<[TargetPixelType; DISPLAY_HEIGHT * DISPLAY_WIDTH]> = StaticCell::new();

#[unsafe(link_section = ".frame_buffer")]
pub static FB2: StaticCell<[TargetPixelType; DISPLAY_HEIGHT * DISPLAY_WIDTH]> = StaticCell::new();

#[cfg(not(feature = "emulator"))]
#[unsafe(link_section = ".heap")]
static SPI_BUS: StaticCell<Mutex<NoopRawMutex, spi::Spi<'_, Async, Master>>> = StaticCell::new();

bind_interrupts!(
    struct Irqs {
        LTDC => ltdc::InterruptHandler<peripherals::LTDC>;
        DMA2_STREAM4 => dma::InterruptHandler<peripherals::DMA2_CH4>;
    }
);

pub struct LtdcPeripheral<'a> {
  work_buffer: &'a mut [TargetPixelType; DISPLAY_HEIGHT * DISPLAY_WIDTH],
  display_buffer: &'a mut [TargetPixelType; DISPLAY_HEIGHT * DISPLAY_WIDTH],
  ltdc: Option<Ltdc<'a, peripherals::LTDC, ltdc::Rgb565>>,
}

impl<'a> LtdcPeripheral<'a> {
  pub fn new() -> Self {
    let work_buffer = unsafe { Self::init_fb_in_place(FB1.uninit()) };
    let display_buffer = unsafe { Self::init_fb_in_place(FB2.uninit()) };

    Self {
      work_buffer,
      display_buffer,
      ltdc: None,
    }
  }

  pub async fn init(&mut self) {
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

      let lcd_spi_bus = Mutex::new(lcd_spi);
      let lcd_spi_bus = SPI_BUS.init(lcd_spi_bus);

      // Wrap it with the adapter
      let mut spi_device = SpiDevice::new(lcd_spi_bus, cs);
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

    self.ltdc.as_mut().unwrap().init(&LtdcConfiguration {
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

    self.ltdc.as_mut().unwrap().init_layer(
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

    self
      .ltdc
      .as_mut()
      .unwrap()
      .set_buffer(
        ltdc::LtdcLayer::Layer1,
        self.display_buffer.as_ptr() as *const _,
      )
      .await
      .unwrap();

    self.ltdc.as_mut().unwrap().enable();
  }

  pub fn get_active_buffer(&mut self) -> &mut [TargetPixelType; DISPLAY_WIDTH * DISPLAY_HEIGHT] {
    self.work_buffer
  }

  pub async fn swap_buffers(&mut self) {
    self
      .ltdc
      .as_mut()
      .unwrap()
      .set_buffer(
        ltdc::LtdcLayer::Layer1,
        self.work_buffer.as_ptr() as *const _,
      )
      .await
      .unwrap();

    core::mem::swap(&mut self.work_buffer, &mut self.display_buffer);
  }

  unsafe fn init_fb_in_place(
    buf: &mut MaybeUninit<[TargetPixelType; DISPLAY_WIDTH * DISPLAY_HEIGHT]>,
  ) -> &mut [TargetPixelType; DISPLAY_WIDTH * DISPLAY_HEIGHT] {
    let ptr = buf.as_mut_ptr();
    unsafe {
      addr_of_mut!((*ptr))
        .write([software_renderer::Rgb565Pixel(0); DISPLAY_WIDTH * DISPLAY_HEIGHT]);

      // Safety: we have written valid bytes to the data structure
      buf.assume_init_mut()
    }
  }
}
