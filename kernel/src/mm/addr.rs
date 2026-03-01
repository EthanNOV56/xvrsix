use core::fmt::{self, Debug, Formatter};

use crate::{
    mm::page_table::Pte,
    riscv::page::{PAGE_SIZE, PGSHIFT},
};

const PA_WIDTH_SV39: usize = 56;
const VA_WIDTH_SV39: usize = 39;
const PPN_WIDTH_SV39: usize = PA_WIDTH_SV39 - PGSHIFT;
const VPN_WIDTH_SV39: usize = VA_WIDTH_SV39 - PGSHIFT;

/// Physical Address
#[repr(C)]
#[derive(Copy, Clone, Ord, PartialOrd, Eq, PartialEq)]
pub struct PhysAddr(pub usize);

/// Virtual Address
#[repr(C)]
#[derive(Copy, Clone, Ord, PartialOrd, Eq, PartialEq)]
pub struct VirtAddr(pub usize);

/// Physical Page Number PPN
#[repr(C)]
#[derive(Copy, Clone, Ord, PartialOrd, Eq, PartialEq)]
pub struct PhysPageNum(pub usize);

/// Virtual Page Number VPN
#[repr(C)]
#[derive(Copy, Clone, Ord, PartialOrd, Eq, PartialEq)]
pub struct VirtPageNum(pub usize);

/// Debugging

impl Debug for VirtAddr {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        f.write_fmt(format_args!("VA:{:#x}", self.0))
    }
}

impl Debug for VirtPageNum {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        f.write_fmt(format_args!("VPN:{:#x}", self.0))
    }
}

impl Debug for PhysAddr {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        f.write_fmt(format_args!("PA:{:#x}", self.0))
    }
}

impl Debug for PhysPageNum {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        f.write_fmt(format_args!("PPN:{:#x}", self.0))
    }
}

/// T: {PhysAddr, VirtAddr, PhysPageNum, VirtPageNum}
/// T -> usize: T.0
/// usize -> T: usize.into()

impl From<usize> for PhysAddr {
    fn from(v: usize) -> Self {
        Self(v & ((1 << PA_WIDTH_SV39) - 1))
    }
}

impl From<usize> for PhysPageNum {
    fn from(v: usize) -> Self {
        Self(v & ((1 << PPN_WIDTH_SV39) - 1))
    }
}

impl From<usize> for VirtAddr {
    fn from(v: usize) -> Self {
        Self(v & ((1 << VA_WIDTH_SV39) - 1))
    }
}

impl From<usize> for VirtPageNum {
    fn from(v: usize) -> Self {
        Self(v & ((1 << VPN_WIDTH_SV39) - 1))
    }
}

impl From<PhysAddr> for usize {
    fn from(v: PhysAddr) -> Self {
        v.0
    }
}

impl From<PhysPageNum> for usize {
    fn from(v: PhysPageNum) -> Self {
        v.0
    }
}

impl From<VirtAddr> for usize {
    fn from(v: VirtAddr) -> Self {
        if v.0 >= (1 << (VA_WIDTH_SV39 - 1)) {
            v.0 | (!((1 << VA_WIDTH_SV39) - 1))
        } else {
            v.0
        }
    }
}

impl From<VirtPageNum> for usize {
    fn from(v: VirtPageNum) -> Self {
        v.0
    }
}

impl VirtAddr {
    /// Get the (floor) virtual page number
    pub fn floor(&self) -> VirtPageNum {
        VirtPageNum(self.0 / PAGE_SIZE)
    }

    /// Get the (ceil) virtual page number
    pub fn ceil(&self) -> VirtPageNum {
        VirtPageNum((self.0 - 1 + PAGE_SIZE) / PAGE_SIZE)
    }

    /// Get the page offset of virtual address
    pub fn page_offset(&self) -> usize {
        self.0 & (PAGE_SIZE - 1)
    }

    /// Check if the virtual address is aligned by page size
    pub fn aligned(&self) -> bool {
        self.page_offset() == 0
    }
}
impl From<VirtAddr> for VirtPageNum {
    fn from(v: VirtAddr) -> Self {
        assert_eq!(v.page_offset(), 0);
        v.floor()
    }
}
impl From<VirtPageNum> for VirtAddr {
    fn from(v: VirtPageNum) -> Self {
        Self(v.0 << PGSHIFT)
    }
}
impl PhysAddr {
    /// Get the (floor) physical page number
    pub fn floor(&self) -> PhysPageNum {
        PhysPageNum(self.0 / PAGE_SIZE)
    }
    /// Get the (ceil) physical page number
    pub fn ceil(&self) -> PhysPageNum {
        PhysPageNum((self.0 - 1 + PAGE_SIZE) / PAGE_SIZE)
    }
    /// Get the page offset of physical address
    pub fn page_offset(&self) -> usize {
        self.0 & (PAGE_SIZE - 1)
    }
    /// Check if the physical address is aligned by page size
    pub fn aligned(&self) -> bool {
        self.page_offset() == 0
    }
}
impl From<PhysAddr> for PhysPageNum {
    fn from(v: PhysAddr) -> Self {
        assert_eq!(v.page_offset(), 0);
        v.floor()
    }
}
impl From<PhysPageNum> for PhysAddr {
    fn from(v: PhysPageNum) -> Self {
        Self(v.0 << PGSHIFT)
    }
}

impl VirtPageNum {
    /// Get the indexes of the page table entry
    pub fn indexes(&self) -> [usize; 3] {
        let mut vpn = self.0;
        let mut idx = [0usize; 3];
        for i in (0..3).rev() {
            idx[i] = vpn & 511;
            vpn >>= 9;
        }
        idx
    }
}

impl PhysAddr {
    /// Get the immutable reference of physical address
    pub fn get_ref<T>(&self) -> &'static T {
        unsafe { (self.0 as *const T).as_ref().unwrap() }
    }
    /// Get the mutable reference of physical address
    pub fn get_mut<T>(&self) -> &'static mut T {
        unsafe { (self.0 as *mut T).as_mut().unwrap() }
    }
}
impl PhysPageNum {
    /// Get the reference of page table(array of ptes)
    pub fn get_pte_array(&self) -> &'static mut [Pte] {
        let pa: PhysAddr = (*self).into();
        unsafe { core::slice::from_raw_parts_mut(pa.0 as *mut Pte, 512) }
    }
    /// Get the reference of page(array of bytes)
    pub fn get_bytes_array(&self) -> &'static mut [u8] {
        let pa: PhysAddr = (*self).into();
        unsafe { core::slice::from_raw_parts_mut(pa.0 as *mut u8, 4096) }
    }
    /// Get the mutable reference of physical address
    pub fn get_mut<T>(&self) -> &'static mut T {
        let pa: PhysAddr = (*self).into();
        pa.get_mut()
    }
}

/// iterator for phy/virt page number
pub trait StepByOne {
    /// step by one element(page number)
    fn step(&mut self);
}
impl StepByOne for VirtPageNum {
    fn step(&mut self) {
        self.0 += 1;
    }
}
impl StepByOne for PhysPageNum {
    fn step(&mut self) {
        self.0 += 1;
    }
}

#[derive(Copy, Clone)]
pub struct SimpleRange<T>
where
    T: StepByOne + Copy + PartialEq + PartialOrd + Debug,
{
    l: T,
    r: T,
}
impl<T> SimpleRange<T>
where
    T: StepByOne + Copy + PartialEq + PartialOrd + Debug,
{
    pub fn new(start: T, end: T) -> Self {
        assert!(start <= end, "start {:?} > end {:?}!", start, end);
        Self { l: start, r: end }
    }
    pub fn get_start(&self) -> T {
        self.l
    }
    pub fn get_end(&self) -> T {
        self.r
    }
}
impl<T> IntoIterator for SimpleRange<T>
where
    T: StepByOne + Copy + PartialEq + PartialOrd + Debug,
{
    type Item = T;
    type IntoIter = SimpleRangeIterator<T>;
    fn into_iter(self) -> Self::IntoIter {
        SimpleRangeIterator::new(self.l, self.r)
    }
}
pub struct SimpleRangeIterator<T>
where
    T: StepByOne + Copy + PartialEq + PartialOrd + Debug,
{
    current: T,
    end: T,
}
impl<T> SimpleRangeIterator<T>
where
    T: StepByOne + Copy + PartialEq + PartialOrd + Debug,
{
    pub fn new(l: T, r: T) -> Self {
        Self { current: l, end: r }
    }
}
impl<T> Iterator for SimpleRangeIterator<T>
where
    T: StepByOne + Copy + PartialEq + PartialOrd + Debug,
{
    type Item = T;
    fn next(&mut self) -> Option<Self::Item> {
        if self.current == self.end {
            None
        } else {
            let t = self.current;
            self.current.step();
            Some(t)
        }
    }
}
pub type VPNRange = SimpleRange<VirtPageNum>;

#[cfg(all(feature = "test", not(target_os = "none")))]
mod tests {
    use super::*;
    use crate::riscv::page::{PAGE_SIZE, PGSHIFT};
    
    /// Test basic address conversions
    #[test]
    fn test_phys_addr_conversions() {
        // Test PhysAddr <-> PhysPageNum conversions
        let addr = PhysAddr(0x12345000); // Page-aligned address
        let ppn = addr.floor();
        assert_eq!(ppn.0, 0x12345000 / PAGE_SIZE);
        
        let addr_from_ppn: PhysAddr = ppn.into();
        assert_eq!(addr_from_ppn.0, ppn.0 << PGSHIFT);
        assert_eq!(addr_from_ppn.0, 0x12345000);
        
        // Test non-aligned address
        let addr2 = PhysAddr(0x12345678);
        let ppn2 = addr2.floor();
        assert_eq!(ppn2.0, 0x12345678 / PAGE_SIZE);
        assert_eq!(addr2.page_offset(), 0x12345678 & (PAGE_SIZE - 1));
    }
    
    /// Test VirtAddr <-> VirtPageNum conversions
    #[test]
    fn test_virt_addr_conversions() {
        let addr = VirtAddr(0x87654321);
        let vpn = addr.floor();
        assert_eq!(vpn.0, 0x87654321 / PAGE_SIZE);
        
        let addr_from_vpn: VirtAddr = vpn.into();
        assert_eq!(addr_from_vpn.0, vpn.0 << PGSHIFT);
        
        // Test ceil for non-aligned addresses
        let addr2 = VirtAddr(0x1001);
        let vpn_ceil = addr2.ceil();
        assert_eq!(vpn_ceil.0, 1); // 0x1001 should ceil to page 1
    }
    
    /// Test address alignment checks
    #[test]
    fn test_address_alignment() {
        let aligned_addr = PhysAddr(0x1000);
        assert!(aligned_addr.aligned());
        
        let unaligned_addr = PhysAddr(0x1001);
        assert!(!unaligned_addr.aligned());
        
        let aligned_virt = VirtAddr(0x2000);
        assert!(aligned_virt.aligned());
        
        let unaligned_virt = VirtAddr(0x2001);
        assert!(!unaligned_virt.aligned());
    }
    
    /// Test VPN indexing for page tables
    #[test]
    fn test_vpn_indexes() {
        // Test with a simple VPN
        let vpn = VirtPageNum(0);
        let indexes = vpn.indexes();
        assert_eq!(indexes, [0, 0, 0]);
        
        // Test with a more complex VPN
        // In SV39, VPN is 27 bits split into 3x9 bit indexes
        let vpn2 = VirtPageNum(0b000000001_000000010_000000011);
        let indexes2 = vpn2.indexes();
        assert_eq!(indexes2, [0b000000001, 0b000000010, 0b000000011]);
        
        // Test with maximum index values (511 = 0b111111111)
        let vpn3 = VirtPageNum(0b111111111_111111111_111111111);
        let indexes3 = vpn3.indexes();
        assert_eq!(indexes3, [511, 511, 511]);
    }
    
    /// Test SimpleRange iterator
    #[test]
    fn test_simple_range_iterator() {
        let range = SimpleRange::new(PhysPageNum(10), PhysPageNum(15));
        let mut iter = range.into_iter();
        
        assert_eq!(iter.next(), Some(PhysPageNum(10)));
        assert_eq!(iter.next(), Some(PhysPageNum(11)));
        assert_eq!(iter.next(), Some(PhysPageNum(12)));
        assert_eq!(iter.next(), Some(PhysPageNum(13)));
        assert_eq!(iter.next(), Some(PhysPageNum(14)));
        assert_eq!(iter.next(), None);
        
        // Test with single element range
        let single_range = SimpleRange::new(PhysPageNum(100), PhysPageNum(101));
        let mut single_iter = single_range.into_iter();
        assert_eq!(single_iter.next(), Some(PhysPageNum(100)));
        assert_eq!(single_iter.next(), None);
    }
    
    /// Test StepByOne trait implementation
    #[test]
    fn test_step_by_one() {
        let mut ppn = PhysPageNum(5);
        ppn.step();
        assert_eq!(ppn.0, 6);
        
        let mut vpn = VirtPageNum(10);
        vpn.step();
        assert_eq!(vpn.0, 11);
    }
}
