// Copyright 2026 The sha1-rattle Authors
// Copyright 2026 The sm3-rattle Authors
// Copyright 2026 The highway-rattle Authors
// Copyright 2026 The subtle-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

// Times the comparisons and choices. This file also compiles against the Rust crate `subtle`, through another `api`,
// with which it compares: see README.md.

use crate::api;
use crate::api::{Choice, ConditionallySelectable, ConstantTimeEq, ConstantTimeGreater, ConstantTimeLess, CtOption};
use std::hint::black_box;
use std::time::Instant;

fn line(name: &str, best: u64, rounds: u64) {
    let hundredths = best * 100 / rounds;
    println!("{:<34} {:>8}.{:02} ns", name, hundredths / 100, hundredths % 100);
}

// The best of 9 runs of `rounds` calls.
macro_rules! time {
    ($name:expr, $rounds:expr, $body:expr) => {{
        let rounds: u64 = $rounds;
        let mut best = u64::MAX;
        for _ in 0..9 {
            let start = Instant::now();
            for _ in 0..rounds {
                $body;
            }
            best = best.min(start.elapsed().as_nanos() as u64);
        }
        line($name, best, rounds);
    }};
}

pub fn all() {
    let a = black_box(vec![7u8; 4096]);
    let b = black_box(vec![7u8; 4096]);
    println!("ct_eq of two equal slices of bytes");
    for (name, len, rounds) in [
        ("  16 bytes", 16, 1_000_000),
        ("  32 bytes", 32, 1_000_000),
        ("  1024 bytes", 1024, 100_000),
        ("  4096 bytes", 4096, 20_000),
    ] {
        time!(name, rounds, {
            black_box(api::bytes_equal(black_box(&a[..len]), black_box(&b[..len])));
        });
    }
    let x = black_box(0x1234_5678_9abc_def0u64);
    let y = black_box(0x1234_5678_9abc_def1u64);
    let c = black_box(Choice::from(1));
    time!("u64 ct_eq", 1_000_000, {
        black_box(black_box(x).ct_eq(&black_box(y)));
    });
    time!("u64 ct_gt", 1_000_000, {
        black_box(black_box(x).ct_gt(&black_box(y)));
    });
    time!("u64 ct_lt", 1_000_000, {
        black_box(black_box(x).ct_lt(&black_box(y)));
    });
    time!("u64 conditional_select", 1_000_000, {
        black_box(u64::conditional_select(&black_box(x), &black_box(y), black_box(c)));
    });
    let p = black_box(1u128 << 100);
    let q = black_box(3u128 << 99);
    time!("u128 ct_gt", 1_000_000, {
        black_box(black_box(p).ct_gt(&black_box(q)));
    });
    let s = black_box([5u64; 32]);
    let t = black_box([6u64; 32]);
    time!("[u64; 32] conditional_select", 200_000, {
        black_box(<[u64; 32]>::conditional_select(&black_box(s), &black_box(t), black_box(c)));
    });
    time!("CtOption<u64> unwrap_or", 1_000_000, {
        black_box(CtOption::new(black_box(x), black_box(c)).unwrap_or(black_box(y)));
    });
}
