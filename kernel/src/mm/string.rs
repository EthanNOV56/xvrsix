#![allow(unsafe_op_in_unsafe_fn)]

//TODO: Capsulate u8 in NonZeroU8/ use ptr::non_null for SAFETY

use core::ptr;

#[inline]
pub unsafe fn memset(dst: *mut u8, c: u8, n: usize) -> *mut u8 {
    ptr::write_bytes(dst, c, n);
    dst
}

#[inline]
pub unsafe fn memcmp(v1: *const u8, v2: *const u8, n: usize) -> bool {
    (0..n).all(|i| v1.add(i).read() == v2.add(i).read())
}

// #[inline]
// pub unsafe fn memmove(dst: *mut u8, src: *const u8, n: usize) -> *mut u8 {
//     ptr::copy(src, dst, n);
// }

// // memcpy exists to placate GCC.  Use memmove.
// #[inline]
// pub unsafe fn memcpy(dst: *mut u8, src: *const u8, n: usize) -> *mut u8 {
//     memmove(dst, src, n);
// }

// int
// strncmp(const char *p, const char *q, uint n)
// {
//   while(n > 0 && *p && *p == *q)
//     n--, p++, q++;
//   if(n == 0)
//     return 0;
//   return (uchar)*p - (uchar)*q;
// }

// char*
// strncpy(char *s, const char *t, int n)
// {
//   char *os;

//   os = s;
//   while(n-- > 0 && (*s++ = *t++) != 0)
//     ;
//   while(n-- > 0)
//     *s++ = 0;
//   return os;
// }

// // Like strncpy but guaranteed to NUL-terminate.
// char*
// safestrcpy(char *s, const char *t, int n)
// {
//   char *os;

//   os = s;
//   if(n <= 0)
//     return os;
//   while(--n > 0 && (*s++ = *t++) != 0)
//     ;
//   *s = 0;
//   return os;
// }

// int
// strlen(const char *s)
// {
//   int n;

//   for(n = 0; s[n]; n++)
//     ;
//   return n;
// }
