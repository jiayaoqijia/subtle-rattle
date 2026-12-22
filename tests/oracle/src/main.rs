// Copyright 2026 The sha1-rattle Authors
// Copyright 2026 The highway-rattle Authors
// Copyright 2026 The subtle-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

//! Writes cases for the vector test, with what the Rust crate `subtle` 2.6.1 gives.
//!
//! A line is `KIND SEED` in base 10, and then the bytes of `cases.rs` in hexadecimal. The kinds are:
//!
//! - `u`: the unsigned integers, with `>` and `<`
//! - `i`: the signed integers
//! - `c`: `Choice`
//! - `s`: slices and arrays
//! - `o`: `CtOption`

mod api;
#[path = "../../vector_test/src/bytes.rs"]
mod bytes;
#[path = "../../vector_test/src/cases.rs"]
mod cases;

use std::io::Write;

fn main() {
    let path = std::env::args().nth(1).expect("the file to write");
    if let Some(folder) = std::path::Path::new(&path).parent() {
        std::fs::create_dir_all(folder).unwrap();
    }
    let mut out = std::io::BufWriter::new(std::fs::File::create(path).unwrap());
    let mut random = bytes::Random { state: 20261223 };
    for _ in 0..4000 {
        for kind in [b'u', b'i', b'c', b's', b'o'] {
            let seed = random.next();
            write!(out, "{} {seed} ", kind as char).unwrap();
            for byte in cases::digests(kind, seed) {
                write!(out, "{byte:02x}").unwrap();
            }
            writeln!(out).unwrap();
        }
    }
}
