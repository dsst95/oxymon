#![cfg(not(feature = "emulator"))]

use embedded_hal::digital::OutputPin;
use embedded_hal_async::delay::DelayNs;
use embedded_hal_async::spi::SpiDevice;

pub struct ILI9341;

impl ILI9341 {
  pub async fn init<'a, TSPI: SpiDevice, TGPIO: OutputPin, TDelay: DelayNs>(
    spi: &'a mut TSPI,
    tim: &mut TDelay,
    dc: &'a mut TGPIO,
  ) {
    // Initialization sequence based on ILI9341 datasheet
    // and https://github.com/STMicroelectronics/stm32-ili9341/blob/main/ili9341.c
    Self::write_command_with_data(spi, dc, 0xCA, &[0xC3, 0x08, 0x50]).await;

    Self::write_command_with_data(spi, dc, Command::PowerControlB as u8, &[0x00, 0xC1, 0x30]).await;
    Self::write_command_with_data(
      spi,
      dc,
      Command::PowerOnSequenceControl as u8,
      &[0x64, 0x03, 0x12, 0x81],
    )
    .await;
    Self::write_command_with_data(
      spi,
      dc,
      Command::DriverTimingControlA as u8,
      &[0x85, 0x00, 0x78],
    )
    .await;
    Self::write_command_with_data(
      spi,
      dc,
      Command::PowerControlA as u8,
      &[0x39, 0x2C, 0x00, 0x34, 0x02],
    )
    .await;
    Self::write_command_with_data(spi, dc, Command::PumpRatioControl as u8, &[0x20]).await;
    Self::write_command_with_data(spi, dc, Command::DriverTimingControlB as u8, &[0x00, 0x00])
      .await;

    Self::write_command_with_data(
      spi,
      dc,
      Command::FrameControlNormalMode as u8,
      &[0x00, 0x1B],
    )
    .await;

    Self::write_command_with_data(
      spi,
      dc,
      Command::DisplayFunctionControl as u8,
      &[0x0A, 0xA2], // VRH[5:0]
    )
    .await;

    Self::write_command_with_data(
      spi,
      dc,
      Command::PowerControl1 as u8,
      &[0x10], // VRH[5:0]
    )
    .await;
    Self::write_command_with_data(
      spi,
      dc,
      Command::PowerControl2 as u8,
      &[0x10], // VRH[5:0]
    )
    .await;
    Self::write_command_with_data(
      spi,
      dc,
      Command::VCOM1 as u8,
      &[0x45, 0x15], // VRH[5:0]
    )
    .await;
    Self::write_command_with_data(
      spi,
      dc,
      Command::VCOM2 as u8,
      &[0x90], // VRH[5:0]
    )
    .await;

    // Set memory access control for landscape orientation (rotate display)
    Self::write_command_with_data(spi, dc, Command::MemoryAccessControl as u8, &[0xA8]).await;
    Self::write_command_with_data(
      spi,
      dc,
      Command::PixelFormat as u8,    // Pixel Format Set
      &[0x55], // 16-bit/pixel RGB565
    )
    .await;
    Self::write_command_with_data(
      spi,
      dc,
      Command::EnableGAMMA3 as u8,
      &[0x00], // VRH[5:0]
    )
    .await;

    Self::write_command_with_data(
      spi,
      dc,
      Command::RgbInterface as u8,
      &[0xC2], // VRH[5:0]
    )
    .await;

    Self::write_command_with_data(
      spi,
      dc,
      Command::DisplayFunctionControl as u8,
      &[0x0A, 0xA7, 0x27, 0x04], // VRH[5:0]
    )
    .await;

    Self::write_command_with_data(
      spi,
      dc,
      Command::ColumnAddressSet as u8,
      &[0x00, 0x00, 0x01, 0x3F], // 0..319
    )
    .await;
    Self::write_command_with_data(
      spi,
      dc,
      Command::PageAddressSet as u8,
      &[0x00, 0x00, 0x00, 0xEF], // 0..239
    )
    .await;
    Self::write_command_with_data(
      spi,
      dc,
      Command::InterfaceControl as u8,
      &[0x01, 0x00, 0x06], // VRH[5:0]
    )
    .await;

    Self::write_command(spi, dc, Command::MemoryWrite as u8).await;
    tim.delay_ms(200).await;

    Self::write_command_with_data(spi, dc, Command::SetGamma as u8, &[0x01]).await;

    Self::write_command_with_data(
      spi,
      dc,
      Command::PositiveGammaCorrection as u8,
      &[
        0x0F, 0x29, 0x24, 0x0C, 0x0E, 0x09, 0x4E, 0x78, 0x3C, 0x09, 0x13, 0x05, 0x17, 0x11, 0x00,
      ],
    )
    .await;

    Self::write_command_with_data(
      spi,
      dc,
      Command::NegativeGammaCorrection as u8,
      &[
        0x00, 0x16, 0x1B, 0x04, 0x11, 0x07, 0x31, 0x33, 0x42, 0x05, 0x0C, 0x0A, 0x28, 0x2F, 0x0F,
      ],
    )
    .await;

    Self::write_command(spi, dc, Command::SleepOut as u8).await;
    tim.delay_ms(200).await;

    Self::write_command(spi, dc, Command::DisplayOn as u8).await;

    Self::write_command(spi, dc, Command::MemoryWrite as u8).await;
  }

  async fn write_command<'a, TSPI: SpiDevice, TGPIO: OutputPin>(
    spi: &'a mut TSPI,
    dc: &'a mut TGPIO,
    command: u8,
  ) {
    dc.set_low().unwrap();
    spi.write(&[command]).await.unwrap();
  }

  async fn write_data<'a, TSPI: SpiDevice, TGPIO: OutputPin>(
    spi: &'a mut TSPI,
    dc: &'a mut TGPIO,
    data: &[u8],
  ) {
    dc.set_high().unwrap();
    spi.write(data).await.unwrap();
  }

  async fn write_command_with_data<'a, TSPI: SpiDevice, TGPIO: OutputPin>(
    spi: &'a mut TSPI,
    dc: &'a mut TGPIO,
    command: u8,
    data: &[u8],
  ) {
    Self::write_command(spi, dc, command).await;
    Self::write_data(spi, dc, data).await;
  }
}

enum Command {
  SleepOut = 0x11,
  SetGamma = 0x26,
  DisplayOn = 0x29,
  ColumnAddressSet = 0x2A,
  PageAddressSet = 0x2B,
  MemoryWrite = 0x2C,
  MemoryAccessControl = 0x36,
  PixelFormat = 0x3A,
  RgbInterface = 0xB0,
  FrameControlNormalMode = 0xB1,
  DisplayFunctionControl = 0xB6,
  PowerControl1 = 0xC0,
  PowerControl2 = 0xC1,
  VCOM1 = 0xC5,
  VCOM2 = 0xC7,
  PositiveGammaCorrection = 0xE0,
  NegativeGammaCorrection = 0xE1,
  InterfaceControl = 0xF6,
  PowerControlA = 0xCB,
  PowerControlB = 0xCF,
  DriverTimingControlA = 0xE8,
  DriverTimingControlB = 0xEA,
  PowerOnSequenceControl = 0xED,
  EnableGAMMA3 = 0xF2,
  PumpRatioControl = 0xF7,
}
