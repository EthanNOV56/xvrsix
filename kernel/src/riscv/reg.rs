macro_rules! reg_access {
    (csr, r, $reg:ident) => {
        paste::paste! {
            #[inline(always)]
            pub fn [<r_ $reg>]() -> usize {
                let mut value: usize;
                unsafe {
                    core::arch::asm!(concat!("csrr {}, ", stringify!($reg)), out(reg) value);
                }
                value
            }
        }
    };

    (csr, w, $reg:ident) => {
        paste::paste! {
            #[inline(always)]
            pub fn [<w_ $reg>](value: usize) {
                unsafe {
                    core::arch::asm!(concat!("csrw ", stringify!($reg), ", {}"), in(reg) value);
                }
            }
        }
    };

    (csr, rw, $reg:ident) => {
        reg_access!(csr, r, $reg);
        reg_access!(csr, w, $reg);
    };

    (reg, r, $reg:ident) => {
        paste::paste! {
            #[inline(always)]
            pub fn [<r_ $reg>]() -> usize {
                let mut value: usize;
                unsafe {
                    core::arch::asm!(concat!("mv {}, ", stringify!($reg)), out(reg) value);
                }
                value
            }
        }
    };

    (reg, w, $reg:ident) => {
        paste::paste! {
            #[inline(always)]
            pub fn [<w_ $reg>](value: usize) {
                unsafe {
                    core::arch::asm!(concat!("mv ", stringify!($reg), ", {}"), in(reg) value);
                }
            }
        }
    };

    (reg, rw, $reg:ident) => {
        reg_access!(reg, r, $reg);
        reg_access!(reg, w, $reg);
    };
}
