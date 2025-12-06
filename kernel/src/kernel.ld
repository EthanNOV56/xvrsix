OUTPUT_ARCH( "riscv" )
ENTRY( _entry )
BASE_ADDRESS = 0x80000000;

SECTIONS
{
  /*
   * ensure that entry.S / _entry is at BASE_ADDRESS,
   * where qemu's -kernel jumps.
   */
  . = BASE_ADDRESS;

  stext = .;
  .text : {
    KEEP(*(.text._entry))
    *(.text .text.*)
    . = ALIGN(0x1000);
    _trampoline = .;
    KEEP(*(.trampoline))
    . = ALIGN(0x1000);
    ASSERT(. - _trampoline == 0x1000, "error: trampoline larger than one page");
    PROVIDE(etext = .);
  }

  etext = .;
  srodata = .;
  .rodata : {
    . = ALIGN(16);
    *(.srodata .srodata.*) /* do not need to distinguish this from .rodata */
    . = ALIGN(16);
    *(.rodata .rodata.*)
  }

  erodata = .;
  sdata = .;
  .data : {
    . = ALIGN(16);
    *(.sdata .sdata.*) /* do not need to distinguish this from .data */
    . = ALIGN(16);
    *(.data .data.*)
  }

  edata = .;
  .bss : {
    __sbss = .;
    . = ALIGN(16);
    *(.stack0)
    . = ALIGN(16);
    *(.sbss .sbss.*) /* do not need to distinguish this from .bss */
    . = ALIGN(16);
    *(.bss .bss.*)
    . = ALIGN(16);
    __ebss = .;
  }

  PROVIDE(end = .);
}
