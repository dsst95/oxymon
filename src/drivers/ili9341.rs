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
    Self::write_command(spi, dc, Command::SoftwareReset as u8).await;
    tim.delay_ms(120).await;

    Self::write_command(spi, dc, Command::SleepOut as u8).await;
    tim.delay_ms(120).await;

    Self::write_command_with_data(
      spi,
      dc,
      Command::ColumnAddressSet as u8,
      &[0x00, 0x00, 0x00, 0xEF], // 0..239
    )
    .await;

    Self::write_command_with_data(
      spi,
      dc,
      Command::PageAddressSet as u8,
      &[0x00, 0x00, 0x01, 0x3F], // 0..319
    )
    .await;

    Self::write_command_with_data(spi, dc, Command::MemoryAccessControl as u8, &[0xC8]).await;
    Self::write_command_with_data(spi, dc, Command::PixelFormat as u8, &[0x50]).await;
    Self::write_command_with_data(spi, dc, Command::RgbInterface as u8, &[0xC2]).await;

    Self::write_command_with_data(
      spi,
      dc,
      Command::InterfaceControl as u8,
      &[0x01, 0x00, 0x02],
    )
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
      &[0x0A, 0xA7, 0x27, 0x04], // VRH[5:0]
    )
    .await;

    Self::write_command(spi, dc, Command::DisplayOn as u8).await;
    tim.delay_ms(120).await;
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
  SoftwareReset = 0x01,
  SleepOut = 0x11,
  DisplayOn = 0x29,
  ColumnAddressSet = 0x2A,
  PageAddressSet = 0x2B,
  MemoryAccessControl = 0x36,
  PixelFormat = 0x3A,
  RgbInterface = 0xB0,
  FrameControlNormalMode = 0xB1,
  DisplayFunctionControl = 0xB6,
  InterfaceControl = 0xF6
}
