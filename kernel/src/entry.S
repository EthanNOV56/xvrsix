   	# qemu -kernel loads the kernel at BASE_ADDRESS
    # and causes each CPU to jump there.
    # kernel.ld causes the following code to
    # be placed at BASE_ADDRESS.
    .section .text
    .globl _entry
_entry:
   	# set up a stack for Rust.
    # stack0 is declared in main.rs,
    # with a 4096-byte stack per CPU.
    # sp = stack0 + (hartid * 4096)
    la sp, stack0
    li a0, 4096
	csrr a1, mhartid
    # addi a1, a1, 1
    # mul a0, a0, a1
    slli a0, a1, 12
    add sp, sp, a0
	# jump to start() in main.rs
    call start

    .section .data
    .align 4
spin:
    j spin
