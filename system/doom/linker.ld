ENTRY(_start)

MEMORY
{
    RAM : ORIGIN = 0x00000000, LENGTH = 16M
}

SECTIONS
{
    .text : {
        *(.text._start)
        *(.text*)
    } > RAM

    .rodata : {
        *(.rodata*)
    } > RAM

    .data : {
        *(.data*)
    } > RAM

    .bss : {
        *(.bss*)
    } > RAM

    .doom_wad : ALIGN(4) {
        __doom_wad_start = .;
        KEEP(*(.doom_wad))
        __doom_wad_end = .;
    } > RAM

    . = ALIGN(8);
    __heap_start = .;
    __heap_end = ORIGIN(RAM) + LENGTH(RAM) - 64K;
    __stack_top = ORIGIN(RAM) + LENGTH(RAM);
}

ASSERT(__heap_start < __heap_end, "no room for the heap")
