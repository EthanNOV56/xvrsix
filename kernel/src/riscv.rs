#![allow(non_snake_case)]

#[macro_use]
pub mod reg;

// which hart (core) is this?
reg_access!(csr, r, mhartid);

pub mod device;
pub mod machine;
pub mod page;
pub mod plic;
pub mod supervisor;
