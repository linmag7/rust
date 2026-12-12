//@ only-alpha
//@ revisions: alpha_unknown_linux_gnu
//@ assembly-output: emit-asm
//@ compile-flags: -Copt-level=2

#![no_std]
#![crate_type = "lib"]

// CHECK-LABEL: alpha_add:
// CHECK: addq
#[no_mangle]
pub extern "C" fn alpha_add(a: u64, b: u64) -> u64 {
    a.wrapping_add(b)
}
