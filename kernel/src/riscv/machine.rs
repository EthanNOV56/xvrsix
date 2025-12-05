// Machine Status Register, mstatus
pub const MSTATUS_MPP_MASK: usize = 3 << 11; // previous mode.
pub const MSTATUS_MPP_M: usize = 3 << 11;
pub const MSTATUS_MPP_S: usize = 1 << 11;
pub const MSTATUS_MPP_U: usize = 0 << 11;
pub const MSTATUS_MIE: usize = 1 << 3; // machine-mode interrupt enable.

reg_access!(csr, rw, mstatus);

// machine exception program counter, holds the
// instruction address to which a return from
// exception will go.
reg_access!(csr, w, mepc);

// Machine-mode Interrupt Enable
pub const MIE_MEIE: usize = 1 << 11; // external
pub const MIE_MTIE: usize = 1 << 7; // timer
pub const MIE_STIE: usize = 1 << 5; // supervisor timer
pub const MIE_MSIE: usize = 1 << 3; // software

reg_access!(csr, rw, mie);

// Machine Exception Delegation
reg_access!(csr, rw, medeleg);

// Machine Interrupt Delegation
reg_access!(csr, rw, mideleg);

reg_access!(csr, w, mscratch);

// Machine-mode Counter-Enable
reg_access!(csr, rw, mcounteren);

// machine-mode cycle counter
reg_access!(csr, r, time);

// Machine-mode interrupt vector
reg_access!(csr, w, mtvec);

// Machine Environment Configuration Register
reg_access!(csr, rw, menvcfg);
