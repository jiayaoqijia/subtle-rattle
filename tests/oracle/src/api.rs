// Copyright 2026 The subtle-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

// The Rust crate, by the names that `cases.rs` calls.

pub use subtle::{Choice, ConditionallySelectable, ConstantTimeEq, ConstantTimeGreater, ConstantTimeLess, CtOption};

pub fn bytes_equal(a: &[u8], b: &[u8]) -> Choice {
    a.ct_eq(b)
}
pub fn words_equal(a: &[u32], b: &[u32]) -> Choice {
    a.ct_eq(b)
}
pub fn arrays_equal(a: &[u64; 3], b: &[u64; 3]) -> Choice {
    a[..].ct_eq(&b[..])
}
pub fn into_option(x: CtOption<u32>) -> Option<u32> {
    Option::from(x)
}
