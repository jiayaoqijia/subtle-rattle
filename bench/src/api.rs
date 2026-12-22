// Copyright 2026 The subtle-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

// The library, by the names that `times.rs` calls. The other `api.rs` has the same names over the other library.

pub use subtle::{Choice, ConditionallySelectable, ConstantTimeEq, ConstantTimeGreater, ConstantTimeLess, CtOption};

pub fn bytes_equal(a: &[u8], b: &[u8]) -> Choice {
    a.ct_eq(&b)
}
