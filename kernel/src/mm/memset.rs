#![allow(unsafe_op_in_unsafe_fn)]

use crate::{
    addr,
    mm::{
        addr::{PhysAddr, PhysPageNum, StepByOne, VPNRange, VirtAddr, VirtPageNum},
        frame::{FrameTracker, frame_alloc},
        memlo::{PHYSTOP, TRAMPOLINE},
        page_table::{PTEFlags, PageTable, Pte},
    },
    riscv::{device::sfence_vma, page::PAGE_SIZE, supervisor::w_satp},
    sync::spinmutex::{Mutex, SpinMutex},
};

use bitflags::bitflags;
use lazy_static::lazy_static;

use alloc::{collections::btree_map::BTreeMap, sync::Arc, vec::Vec};
use core::arch::asm;
use log::info;

lazy_static! {
    /// The kernel's initial memory mapping(kernel address space)
    pub static ref KERNEL_SPACE: Arc<SpinMutex<MemorySet>> =
        Arc::new(SpinMutex::new(MemorySet::new_kernel()));
}

#[derive(Copy, Clone, PartialEq, Debug)]
pub enum MapType {
    Identical,
    Framed,
}

bitflags! {
    /// map permission corresponding to that in pte: `R W X U`
    #[derive(Clone, Copy)]
    pub struct MapPermission: u8 {
        ///Readable
        const R = 1 << 1;
        ///Writable
        const W = 1 << 2;
        ///Excutable
        const X = 1 << 3;
        ///Accessible in U mode
        const U = 1 << 4;
    }
}

/// the kernel token
pub unsafe fn kernel_token() -> usize {
    // 获取锁然后返回 token
    let kernel_space = KERNEL_SPACE.lock();
    kernel_space.token()
}

/// address space
pub struct MemorySet {
    pub page_table: PageTable,
    pub areas: Vec<MapArea>,
}

impl MemorySet {
    /// Create a new empty `MemorySet`.
    pub fn new_bare() -> Self {
        Self {
            page_table: PageTable::new(),
            areas: Vec::new(),
        }
    }
    /// Get he page table token
    pub fn token(&self) -> usize {
        self.page_table.token()
    }
    /// Assume that no conflicts.
    pub fn insert_framed_area(
        &mut self,
        start_va: VirtAddr,
        end_va: VirtAddr,
        permission: MapPermission,
    ) {
        self.push(
            MapArea::new(start_va, end_va, MapType::Framed, permission),
            None,
        );
    }
    /// remove a area
    pub fn remove_area_with_start_vpn(&mut self, start_vpn: VirtPageNum) {
        if let Some((idx, area)) = self
            .areas
            .iter_mut()
            .enumerate()
            .find(|(_, area)| area.vpn_range.get_start() == start_vpn)
        {
            area.unmap(&mut self.page_table);
            self.areas.remove(idx);
            sfence_vma();
        }
    }
    /// Add a new MapArea into this MemorySet.
    /// Assuming that there are no conflicts in the virtual address
    /// space.
    fn push(&mut self, mut map_area: MapArea, data: Option<&[u8]>) {
        map_area.map(&mut self.page_table);
        if let Some(data) = data {
            map_area.copy_data(&mut self.page_table, data);
        }
        self.areas.push(map_area);
    }
    /// Mention that trampoline is not collected by areas.
    fn map_trampoline(&mut self) {
        self.page_table.map(
            VirtAddr::from(TRAMPOLINE).into(),
            PhysAddr::from(addr!(_trampoline)).into(),
            PTEFlags::R | PTEFlags::X,
        );
    }

    /// Without kernel stacks.
    pub fn new_kernel() -> Self {
        let mut memory_set = Self::new_bare();
        // map trampoline
        memory_set.map_trampoline();
        // map kernel sections
        info!(".text [{:#x}, {:#x})", addr!(stext), addr!(etext));
        info!(".rodata [{:#x}, {:#x})", addr!(srodata), addr!(erodata));
        info!(".data [{:#x}, {:#x})", addr!(sdata), addr!(edata));
        info!(".bss [{:#x}, {:#x})", addr!(sbss), addr!(ebss));
        info!("mapping .text section");
        memory_set.push(
            MapArea::new(
                addr!(stext).into(),
                addr!(etext).into(),
                MapType::Identical,
                MapPermission::R | MapPermission::X,
            ),
            None,
        );
        info!("mapping .rodata section");
        memory_set.push(
            MapArea::new(
                addr!(srodata).into(),
                addr!(erodata).into(),
                MapType::Identical,
                MapPermission::R,
            ),
            None,
        );
        info!("mapping .data section");
        memory_set.push(
            MapArea::new(
                addr!(sdata).into(),
                addr!(edata).into(),
                MapType::Identical,
                MapPermission::R | MapPermission::W,
            ),
            None,
        );
        info!("mapping .bss section");
        memory_set.push(
            MapArea::new(
                addr!(sbss_with_stack).into(),
                addr!(ebss).into(),
                MapType::Identical,
                MapPermission::R | MapPermission::W,
            ),
            None,
        );
        info!("mapping physical memory");
        memory_set.push(
            MapArea::new(
                addr!(ekernel).into(),
                PHYSTOP.into(),
                MapType::Identical,
                MapPermission::R | MapPermission::W,
            ),
            None,
        );
        // 映射 UART 设备 (内存映射 I/O)
        use crate::mm::memlo::UART0;
        const UART_SIZE: usize = 0x1000; // 典型 UART 寄存器空间大小
        info!("mapping UART at {:#x}", UART0);
        memory_set.push(
            MapArea::new(
                UART0.into(),
                (UART0 + UART_SIZE).into(),
                MapType::Identical,
                MapPermission::R | MapPermission::W,
            ),
            None,
        );
        
        // 映射 QEMU 测试设备 (用于关机)
        const VIRT_TEST: usize = 0x100000;
        const TEST_SIZE: usize = 0x1000;
        info!("mapping test device at {:#x}", VIRT_TEST);
        memory_set.push(
            MapArea::new(
                VIRT_TEST.into(),
                (VIRT_TEST + TEST_SIZE).into(),
                MapType::Identical,
                MapPermission::R | MapPermission::W,
            ),
            None,
        );
        memory_set
    }
    // /// Include sections in elf and trampoline and TrapContext and user stack,
    // /// also returns user_sp_base and entry point.
    // pub fn from_elf(elf_data: &[u8]) -> (Self, usize, usize) {
    //     let mut memory_set = Self::new_bare();
    //     // map trampoline
    //     memory_set.map_trampoline();
    //     // map program headers of elf, with U flag
    //     let elf = xmas_elf::ElfFile::new(elf_data).unwrap();
    //     let elf_header = elf.header;
    //     let magic = elf_header.pt1.magic;
    //     assert_eq!(magic, [0x7f, 0x45, 0x4c, 0x46], "invalid elf!");
    //     let ph_count = elf_header.pt2.ph_count();
    //     let mut max_end_vpn = VirtPageNum(0);
    //     for i in 0..ph_count {
    //         let ph = elf.program_header(i).unwrap();
    //         if ph.get_type().unwrap() == xmas_elf::program::Type::Load {
    //             let start_va: VirtAddr = (ph.virtual_addr() as usize).into();
    //             let end_va: VirtAddr = ((ph.virtual_addr() + ph.mem_size()) as usize).into();
    //             let mut map_perm = MapPermission::U;
    //             let ph_flags = ph.flags();
    //             if ph_flags.is_read() {
    //                 map_perm |= MapPermission::R;
    //             }
    //             if ph_flags.is_write() {
    //                 map_perm |= MapPermission::W;
    //             }
    //             if ph_flags.is_execute() {
    //                 map_perm |= MapPermission::X;
    //             }
    //             let map_area = MapArea::new(start_va, end_va, MapType::Framed, map_perm);
    //             max_end_vpn = map_area.vpn_range.get_end();
    //             memory_set.push(
    //                 map_area,
    //                 Some(&elf.input[ph.offset() as usize..(ph.offset() + ph.file_size()) as usize]),
    //             );
    //         }
    //     }
    //     // map user stack with U flags
    //     let max_end_va: VirtAddr = max_end_vpn.into();
    //     let mut user_stack_base: usize = max_end_va.into();
    //     user_stack_base += PAGE_SIZE;
    //     (
    //         memory_set,
    //         user_stack_base,
    //         elf.header.pt2.entry_point() as usize,
    //     )
    // }
    // /// Create a new address space by copy code&data from a exited process's address space.
    // pub fn from_existed_user(user_space: &Self) -> Self {
    //     let mut memory_set = Self::new_bare();
    //     // map trampoline
    //     memory_set.map_trampoline();
    //     // copy data sections/trap_context/user_stack
    //     for area in user_space.areas.iter() {
    //         let new_area = MapArea::from_another(area);
    //         memory_set.push(new_area, None);
    //         // copy data from another space
    //         for vpn in area.vpn_range {
    //             let src_ppn = user_space.translate(vpn).unwrap().ppn();
    //             let dst_ppn = memory_set.translate(vpn).unwrap().ppn();
    //             dst_ppn
    //                 .get_bytes_array()
    //                 .copy_from_slice(src_ppn.get_bytes_array());
    //         }
    //     }
    //     memory_set
    // }
    /// Change page table by writing satp CSR Register.
    pub fn activate(&self) {
        early_debug_mem("[activate] sfence_vma\n");
        sfence_vma();
        let satp = self.page_table.token();
        // 简单输出 satp 值（以十六进制字符形式）
        early_debug_mem("[activate] satp=0x");
        // 输出 satp 的十六进制表示
        let mut val = satp;
        for i in (0..16).rev().step_by(4) {
            let nibble = (val >> i) & 0xF;
            let c = if nibble < 10 {
                b'0' + nibble as u8
            } else {
                b'A' + (nibble - 10) as u8
            };
            early_debug_mem(core::str::from_utf8(&[c]).unwrap());
        }
        early_debug_mem("\n");
        w_satp(satp);
        early_debug_mem("[activate] sfence_vma after\n");
        sfence_vma();
        early_debug_mem("[activate] done\n");
    }
    /// Translate a virtual page number to a page table entry
    pub fn translate(&self, vpn: VirtPageNum) -> Option<Pte> {
        self.page_table.translate(vpn)
    }

    ///Remove all `MapArea`
    pub fn recycle_data_pages(&mut self) {
        self.areas.clear();
    }

    /// shrink the area to new_end
    #[allow(unused)]
    pub fn shrink_to(&mut self, start: VirtAddr, new_end: VirtAddr) -> bool {
        if let Some(area) = self
            .areas
            .iter_mut()
            .find(|area| area.vpn_range.get_start() == start.floor())
        {
            area.shrink_to(&mut self.page_table, new_end.ceil());
            true
        } else {
            false
        }
    }

    /// append the area to new_end
    #[allow(unused)]
    pub fn append_to(&mut self, start: VirtAddr, new_end: VirtAddr) -> bool {
        if let Some(area) = self
            .areas
            .iter_mut()
            .find(|area| area.vpn_range.get_start() == start.floor())
        {
            area.append_to(&mut self.page_table, new_end.ceil());
            true
        } else {
            false
        }
    }
}

pub struct MapArea {
    pub vpn_range: VPNRange,
    pub data_frames: BTreeMap<VirtPageNum, FrameTracker>,
    pub map_type: MapType,
    pub map_perm: MapPermission,
}

impl MapArea {
    pub fn new(
        start_va: VirtAddr,
        end_va: VirtAddr,
        map_type: MapType,
        map_perm: MapPermission,
    ) -> Self {
        let start_vpn: VirtPageNum = start_va.floor();
        let end_vpn: VirtPageNum = end_va.ceil();
        Self {
            vpn_range: VPNRange::new(start_vpn, end_vpn),
            data_frames: BTreeMap::new(),
            map_type,
            map_perm,
        }
    }
    pub fn from_another(another: &Self) -> Self {
        Self {
            vpn_range: VPNRange::new(another.vpn_range.get_start(), another.vpn_range.get_end()),
            data_frames: BTreeMap::new(),
            map_type: another.map_type,
            map_perm: another.map_perm,
        }
    }
    pub fn map_one(&mut self, page_table: &mut PageTable, vpn: VirtPageNum) {
        let ppn: PhysPageNum;
        match self.map_type {
            MapType::Identical => {
                ppn = PhysPageNum(vpn.0);
            }
            MapType::Framed => {
                let frame = frame_alloc().unwrap();
                ppn = frame.ppn;
                self.data_frames.insert(vpn, frame);
            }
        }
        let pte_flags = PTEFlags::from_bits(self.map_perm.bits()).unwrap();
        page_table.map(vpn, ppn, pte_flags);
    }
    pub fn unmap_one(&mut self, page_table: &mut PageTable, vpn: VirtPageNum) {
        if self.map_type == MapType::Framed {
            self.data_frames.remove(&vpn);
        }
        page_table.unmap(vpn);
    }
    pub fn map(&mut self, page_table: &mut PageTable) {
        for vpn in self.vpn_range {
            self.map_one(page_table, vpn);
        }
    }
    pub fn unmap(&mut self, page_table: &mut PageTable) {
        for vpn in self.vpn_range {
            self.unmap_one(page_table, vpn);
        }
    }
    #[allow(unused)]
    pub fn shrink_to(&mut self, page_table: &mut PageTable, new_end: VirtPageNum) {
        for vpn in VPNRange::new(new_end, self.vpn_range.get_end()) {
            self.unmap_one(page_table, vpn)
        }
        self.vpn_range = VPNRange::new(self.vpn_range.get_start(), new_end);
    }
    #[allow(unused)]
    pub fn append_to(&mut self, page_table: &mut PageTable, new_end: VirtPageNum) {
        for vpn in VPNRange::new(self.vpn_range.get_end(), new_end) {
            self.map_one(page_table, vpn)
        }
        self.vpn_range = VPNRange::new(self.vpn_range.get_start(), new_end);
    }
    /// data: start-aligned but maybe with shorter length
    /// assume that all frames were cleared before
    pub fn copy_data(&mut self, page_table: &mut PageTable, data: &[u8]) {
        assert_eq!(self.map_type, MapType::Framed);
        let mut start: usize = 0;
        let mut current_vpn = self.vpn_range.get_start();
        let len = data.len();
        loop {
            let src = &data[start..len.min(start + PAGE_SIZE)];
            let dst = &mut page_table
                .translate(current_vpn)
                .unwrap()
                .ppn()
                .get_bytes_array()[..src.len()];
            dst.copy_from_slice(src);
            start += PAGE_SIZE;
            if start >= len {
                break;
            }
            current_vpn.step();
        }
    }
}

pub fn kvminit() {
    let _ = &KERNEL_SPACE;
}

pub fn kvminithart() {
    // 早期调试
    early_debug_mem("[kvminithart] entering\n");
    
    // 获取锁然后激活内核地址空间
    early_debug_mem("[kvminithart] locking kernel space\n");
    let kernel_space = KERNEL_SPACE.lock();
    early_debug_mem("[kvminithart] activating\n");
    kernel_space.activate();
    early_debug_mem("[kvminithart] done\n");
}

/// 早期调试输出，直接写入 UART 寄存器
fn early_debug_mem(s: &str) {
    const UART0: usize = 0x10000000;
    const THR: usize = 0; // 传输保持寄存器
    const LSR: usize = 5; // 线路状态寄存器
    const LSR_TX_IDLE: u8 = 1 << 5; // 传输保持寄存器空闲
    
    for byte in s.bytes() {
        // 等待 UART 传输空闲
        unsafe {
            while (core::ptr::read_volatile((UART0 + LSR) as *const u8) & LSR_TX_IDLE) == 0 {
                core::hint::spin_loop();
            }
            // 写入字符
            core::ptr::write_volatile((UART0 + THR) as *mut u8, byte);
        }
    }
}
