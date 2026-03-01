   	# qemu -kernel loads the kernel at BASE_ADDRESS
    # and causes each CPU to jump there.
    # kernel.ld causes the following code to
    # be placed at BASE_ADDRESS.
    .section .text.entry
    .globl _entry
_entry:
    # S-mode入口点 (从OpenSBI跳转而来)
    # OpenSBI将hartid放在a0寄存器中
    
   	# set up a stack for Rust.
    # stack0 is declared in main.rs,
    # with a 4096-byte stack per CPU.
    # sp = stack0 + ((hartid + 1) * 4096)
    la sp, stack0
    li t0, 1024*4
    mv a1, a0      # 从a0获取hartid
	addi a1, a1, 1
    slli t0, a1, 12
    add sp, sp, t0
    
	# jump to start() in main.rs
    call start