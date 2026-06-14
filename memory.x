MEMORY
{
  RAM (xrw)      : ORIGIN = 0x20000000, LENGTH = 192K
  CCMRAM (xrw)   : ORIGIN = 0x10000000, LENGTH = 64K
  FLASH (rx)     : ORIGIN = 0x8000000,  LENGTH = 2M
  SDRAM (xrw)    : ORIGIN = 0xD0000000, LENGTH = 8M
}

SECTIONS {
  .frame_buffer (NOLOAD) : {
    . = ALIGN(4);
    *(.frame_buffer);
    . = ALIGN(4);
  } > SDRAM

  .heap (NOLOAD) : {
    . = ALIGN(4);
    _heap_start = .;
    _heap_end = . + 400K; /* 400 KB heap size */
    . = ALIGN(4);
  } > SDRAM
}
