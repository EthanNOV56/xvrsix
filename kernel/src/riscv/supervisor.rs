// Supervisor Status Register, sstatus
pub const SSTATUS_SPP: usize = 1 << 8; // Previous mode, 1=Supervisor, 0=User
pub const SSTATUS_SPIE: usize = 1 << 5; // Supervisor Previous Interrupt Enable
pub const SSTATUS_UPIE: usize = 1 << 4; // User Previous Interrupt Enable
pub const SSTATUS_SIE: usize = 1 << 1; // Supervisor Interrupt Enable
pub const SSTATUS_UIE: usize = 1 << 0; // User Interrupt Enable

reg_access!(csr, rw, sstatus);

// Supervisor Interrupt Pending
reg_access!(csr, rw, sip);

// Supervisor Interrupt Enable
pub const SIE_SEIE: usize = 1 << 9; // external
pub const SIE_STIE: usize = 1 << 5; // timer
pub const SIE_SSIE: usize = 1 << 1; // software

reg_access!(csr, rw, sie);

// supervisor exception program counter, holds the
// instruction address to which a return from
// exception will go.
reg_access!(csr, rw, sepc);

// Supervisor Trap-Vector Base Address
// low two bits are mode.
reg_access!(csr, rw, stvec);

// supervisor address translation and protection;
// holds the address of the page table.
reg_access!(csr, rw, satp);

// Supervisor Scratch register, for early trap handler in trampoline.S.
reg_access!(csr, w, sscratch);

// Supervisor Trap Cause
reg_access!(csr, r, scause);

// Supervisor Trap Value
reg_access!(csr, r, stval);

// Supervisor Timer Comparison Register
reg_access!(csr, rw, stimecmp);
