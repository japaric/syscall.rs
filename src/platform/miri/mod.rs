// Copyright 2014 The syscall.rs Project Developers. See the
// COPYRIGHT file at the top-level directory of this distribution.
//
// Licensed under the Apache License, Version 2.0 <LICENSE-APACHE or
// http://www.apache.org/licenses/LICENSE-2.0> or the MIT license
// <LICENSE-MIT or http://opensource.org/licenses/MIT>, at your
// option. This file may not be copied, modified, or distributed
// except according to those terms.

//! This library was built for Miri.
//!
//! Miri does not support inline assembly, so syscalls are routed through
//! the `syscall` function, which Miri intercepts in its foreign-item shim.

use core::ffi::c_long;

extern "C" {
    fn syscall(num: c_long, ...) -> c_long;
}

#[cfg(all(
    any(target_os = "linux", target_os = "android"),
    target_arch = "aarch64"
))]
#[path = "../linux-aarch64/nr.rs"]
pub mod nr;

#[cfg(all(any(target_os = "linux", target_os = "android"), target_arch = "arm"))]
#[path = "../linux-armeabi/nr.rs"]
pub mod nr;

#[cfg(all(any(target_os = "linux", target_os = "android"), target_arch = "mips"))]
#[path = "../linux-mips/nr.rs"]
pub mod nr;

#[cfg(all(
    any(target_os = "linux", target_os = "android"),
    target_arch = "mips64"
))]
#[path = "../linux-mips64/nr.rs"]
pub mod nr;

#[cfg(all(
    any(target_os = "linux", target_os = "android"),
    target_arch = "powerpc"
))]
#[path = "../linux-powerpc/nr.rs"]
pub mod nr;

#[cfg(all(
    any(target_os = "linux", target_os = "android"),
    target_arch = "powerpc64"
))]
#[path = "../linux-powerpc64/nr.rs"]
pub mod nr;

#[cfg(all(
    any(target_os = "linux", target_os = "android"),
    target_arch = "riscv64"
))]
#[path = "../linux-riscv64/nr.rs"]
pub mod nr;

#[cfg(all(
    any(target_os = "linux", target_os = "android"),
    target_arch = "sparc64"
))]
#[path = "../linux-sparc64/nr.rs"]
pub mod nr;

#[cfg(all(any(target_os = "linux", target_os = "android"), target_arch = "x86"))]
#[path = "../linux-x86/nr.rs"]
pub mod nr;

#[cfg(all(
    any(target_os = "linux", target_os = "android"),
    target_arch = "x86_64"
))]
#[path = "../linux-x86_64/nr.rs"]
pub mod nr;

#[cfg(all(target_os = "freebsd", target_arch = "x86_64"))]
#[path = "../freebsd-x86_64/nr.rs"]
pub mod nr;

#[cfg(all(target_os = "macos", target_arch = "x86_64"))]
#[path = "../macos-x86_64/nr.rs"]
pub mod nr;

#[cfg(all(target_os = "macos", target_arch = "aarch64"))]
#[path = "../macos-aarch64/nr.rs"]
pub mod nr;

#[inline(always)]
pub unsafe fn syscall0(n: usize) -> usize {
    syscall(n as c_long) as usize
}

#[inline(always)]
pub unsafe fn syscall1(n: usize, a1: usize) -> usize {
    syscall(n as c_long, a1 as c_long) as usize
}

#[inline(always)]
pub unsafe fn syscall2(n: usize, a1: usize, a2: usize) -> usize {
    syscall(n as c_long, a1 as c_long, a2 as c_long) as usize
}

#[inline(always)]
pub unsafe fn syscall3(n: usize, a1: usize, a2: usize, a3: usize) -> usize {
    syscall(n as c_long, a1 as c_long, a2 as c_long, a3 as c_long) as usize
}

#[inline(always)]
pub unsafe fn syscall4(n: usize, a1: usize, a2: usize, a3: usize, a4: usize) -> usize {
    syscall(
        n as c_long,
        a1 as c_long,
        a2 as c_long,
        a3 as c_long,
        a4 as c_long,
    ) as usize
}

#[inline(always)]
pub unsafe fn syscall5(n: usize, a1: usize, a2: usize, a3: usize, a4: usize, a5: usize) -> usize {
    syscall(
        n as c_long,
        a1 as c_long,
        a2 as c_long,
        a3 as c_long,
        a4 as c_long,
        a5 as c_long,
    ) as usize
}

#[inline(always)]
pub unsafe fn syscall6(
    n: usize,
    a1: usize,
    a2: usize,
    a3: usize,
    a4: usize,
    a5: usize,
    a6: usize,
) -> usize {
    syscall(
        n as c_long,
        a1 as c_long,
        a2 as c_long,
        a3 as c_long,
        a4 as c_long,
        a5 as c_long,
        a6 as c_long,
    ) as usize
}
