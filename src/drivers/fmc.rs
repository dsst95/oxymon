use embassy_stm32::Peripherals;
use embassy_stm32::fmc::Fmc;
use embassy_time::Delay;
use embedded_alloc::LlffHeap as Heap;

#[global_allocator]
static HEAP: Heap = Heap::empty();

// Linker-provided SDRAM heap symbols
unsafe extern "C" {
  static _heap_start: u8;
  static _heap_end: u8;
}

pub fn init() {
  let peripherals = unsafe { Peripherals::steal() };

  let mut sdram = Fmc::sdram_a12bits_d16bits_4banks_bank2(
    peripherals.FMC,
    peripherals.PF0,
    peripherals.PF1,
    peripherals.PF2,
    peripherals.PF3,
    peripherals.PF4,
    peripherals.PF5,
    peripherals.PF12,
    peripherals.PF13,
    peripherals.PF14,
    peripherals.PF15,
    peripherals.PG0,
    peripherals.PG1,
    peripherals.PG4,
    peripherals.PG5,
    peripherals.PD14,
    peripherals.PD15,
    peripherals.PD0,
    peripherals.PD1,
    peripherals.PE7,
    peripherals.PE8,
    peripherals.PE9,
    peripherals.PE10,
    peripherals.PE11,
    peripherals.PE12,
    peripherals.PE13,
    peripherals.PE14,
    peripherals.PE15,
    peripherals.PD8,
    peripherals.PD9,
    peripherals.PD10,
    peripherals.PE0,
    peripherals.PE1,
    peripherals.PB5,
    peripherals.PG8,
    peripherals.PG15,
    peripherals.PB6,
    peripherals.PF11,
    peripherals.PC0,
    stm32_fmc::devices::is42s16400j_7::Is42s16400j {},
  );

  let mut delay = Delay;

  // Initialize heap from SDRAM
  unsafe {
    sdram.init(&mut delay);

    let heap_start = &_heap_start as *const u8 as usize;
    let heap_end = &_heap_end as *const u8 as usize;
    let heap_size = heap_end - heap_start;
    HEAP.init(heap_start, heap_size);
  }
}
