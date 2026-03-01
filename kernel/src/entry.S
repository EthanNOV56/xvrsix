   	# qemu -kernel loads the kernel at BASE_ADDRESS
    # and causes each CPU to jump there.
    # kernel.ld causes the following code to
    # be placed at BASE_ADDRESS.
    .section .text.entry
    .globl _entry
_entry:
    # Debug: entry point reached
    li a0, 'E'
    li a7, 1
    li a6, 0
    ecall
    
   	# set up a stack for Rust.
    # stack0 is declared in main.rs,
    # with a 4096-byte stack per CPU.
    # sp = stack0 + ((hartid + 1) * 4096)
    la sp, stack0
    li a0, 1024*4
	csrr a1, mhartid
	addi a1, a1, 1
    slli a0, a1, 12
    add sp, sp, a0
    
    # Debug: before calling start
    li a0, 'S'
    li a7, 1
    li a6, 0
    ecall
    
	# jump to start() in main.rs
    call start
