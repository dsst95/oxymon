use embassy_stm32::{Config, Peripherals};
use embassy_stm32::ltdc;
use embassy_stm32::time::Hertz;

pub fn init() -> Peripherals {
  let mut config = Config::default();
  {
    use embassy_stm32::rcc::*;
    config.rcc.hse = Some(Hse {
      freq: Hertz::mhz(8),
      mode: HseMode::Oscillator,
    });
    config.rcc.pll_src = PllSource::Hse;
    config.rcc.pll = Some(Pll {
      prediv: PllPreDiv::Div4,
      mul: PllMul::Mul144,
      divp: Some(PllPDiv::Div2),
      divq: Some(PllQDiv::Div6),
      divr: None,
    });
    config.rcc.ahb_pre = AHBPrescaler::Div1;
    config.rcc.apb1_pre = APBPrescaler::Div4;
    config.rcc.apb2_pre = APBPrescaler::Div2;
    config.rcc.sys = Sysclk::Pll1P;

    // Configure SAI PLL for LTDC
    config.rcc.pllsai = Some(Pll {
      prediv: PllPreDiv::Div4,
      mul: PllMul::Mul96,
      divp: None,
      divq: Some(PllQDiv::Div4),
      divr: Some(PllRDiv::Div4),
    });

    config.rcc.lcd_div = Some(ltdc::LcdClockDiv::Div8);
  }
  embassy_stm32::init(config)
}
