ENTRY(_gucci_morty)

MEMORY
{
    RAM : ORIGIN = 0x00000000, LENGTH = 16M
}

SECTIONS
{
    .text : {
        *(.text._gucci_morty)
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

    . = ALIGN(8);
    __heap_start = .;
    __heap_end = ORIGIN(RAM) + LENGTH(RAM) - 16K;
    __stack_top = ORIGIN(RAM) + LENGTH(RAM);
}
