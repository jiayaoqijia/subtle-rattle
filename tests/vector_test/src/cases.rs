// Copyright 2026 The subtle-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

// The results of one line of the test file, as bytes, one after the other. tests/oracle compiles this file too, with
// an `api` over the Rust crate, so both programs make the same calls.

use crate::api;
use crate::api::{Choice, ConditionallySelectable, ConstantTimeEq, ConstantTimeGreater, ConstantTimeLess, CtOption};
use crate::bytes::Random;

/// Pairs of each type in one line
const PAIRS: u64 = 16;

pub fn digests(kind: u8, seed: u64) -> Vec<u8> {
    let mut random = Random { state: seed };
    let mut out: Vec<u8> = Vec::new();
    let mut i = 0;
    while i < PAIRS {
        match kind {
            b'u' => unsigned(&mut random, &mut out),
            b'i' => signed(&mut random, &mut out),
            b'c' => choices(&mut out),
            b's' => slices(&mut random, &mut out),
            _ => options(&mut random, &mut out),
        }
        i += 1;
    }
    out
}

fn bit(choice: Choice) -> u8 {
    choice.unwrap_u8()
}

/// Each way to choose, as a `Choice`
fn choice(c: u64) -> Choice {
    Choice::from((c % 2) as u8)
}

macro_rules! numbers {
    ($($pick:ident, $other:ident, $t:ident, $bits:expr;)*) => {$(
        /// A number, with the edges often
        fn $pick(random: &mut Random) -> $t {
            let any = (random.wide() >> (128 - $bits)) as $t;
            match random.next() % 7 {
                0 => 0,
                1 => $t::MAX,
                2 => 1,
                3 => $t::MAX / 2,
                4 => $t::MAX / 2 + 1,
                _ => any,
            }
        }

        /// A second number, often equal to the first or next to it
        fn $other(random: &mut Random, a: $t) -> $t {
            match random.next() % 5 {
                0 => a,
                1 => a.wrapping_add(1),
                2 => a.wrapping_sub(1),
                _ => $pick(random),
            }
        }
    )*};
}

numbers! {
    pick8, other8, u8, 8;
    pick16, other16, u16, 16;
    pick32, other32, u32, 32;
    pick64, other64, u64, 64;
    pick128, other128, u128, 128;
}

macro_rules! all_of {
    ($($name:ident, $t:ident;)*) => {$(
        /// Each comparison and choice of two numbers
        fn $name(out: &mut Vec<u8>, a: $t, b: $t, c: Choice) {
            out.push(bit(a.ct_eq(&b)));
            out.push(bit(a.ct_ne(&b)));
            out.extend_from_slice(&$t::conditional_select(&a, &b, c).to_le_bytes());
            let mut x = a;
            x.conditional_assign(&b, c);
            out.extend_from_slice(&x.to_le_bytes());
            let mut p = a;
            let mut q = b;
            $t::conditional_swap(&mut p, &mut q, c);
            out.extend_from_slice(&p.to_le_bytes());
            out.extend_from_slice(&q.to_le_bytes());
        }
    )*};
}

all_of! {
    all_u8, u8;
    all_u16, u16;
    all_u32, u32;
    all_u64, u64;
    all_u128, u128;
    all_i8, i8;
    all_i16, i16;
    all_i32, i32;
    all_i64, i64;
    all_i128, i128;
}

macro_rules! order_of {
    ($($name:ident, $t:ident;)*) => {$(
        /// `>` and `<` of two numbers, both ways
        fn $name(out: &mut Vec<u8>, a: $t, b: $t) {
            out.push(bit(a.ct_gt(&b)));
            out.push(bit(a.ct_lt(&b)));
            out.push(bit(b.ct_gt(&a)));
            out.push(bit(b.ct_lt(&a)));
        }
    )*};
}

order_of! {
    order_u8, u8;
    order_u16, u16;
    order_u32, u32;
    order_u64, u64;
    order_u128, u128;
}

fn unsigned(random: &mut Random, out: &mut Vec<u8>) {
    let c = choice(random.next());
    let a = pick8(random);
    let b = other8(random, a);
    all_u8(out, a, b, c);
    order_u8(out, a, b);
    let a = pick16(random);
    let b = other16(random, a);
    all_u16(out, a, b, c);
    order_u16(out, a, b);
    let a = pick32(random);
    let b = other32(random, a);
    all_u32(out, a, b, c);
    order_u32(out, a, b);
    let a = pick64(random);
    let b = other64(random, a);
    all_u64(out, a, b, c);
    order_u64(out, a, b);
    let a = pick128(random);
    let b = other128(random, a);
    all_u128(out, a, b, c);
    order_u128(out, a, b);
    let a = pick64(random) as usize;
    let b = other64(random, a as u64) as usize;
    out.push(bit(a.ct_eq(&b)));
    out.push(bit(a.ct_ne(&b)));
}

fn signed(random: &mut Random, out: &mut Vec<u8>) {
    let c = choice(random.next());
    let a = pick8(random);
    let b = other8(random, a);
    all_i8(out, a.cast_signed(), b.cast_signed(), c);
    let a = pick16(random);
    let b = other16(random, a);
    all_i16(out, a.cast_signed(), b.cast_signed(), c);
    let a = pick32(random);
    let b = other32(random, a);
    all_i32(out, a.cast_signed(), b.cast_signed(), c);
    let a = pick64(random);
    let b = other64(random, a);
    all_i64(out, a.cast_signed(), b.cast_signed(), c);
    let a = pick128(random);
    let b = other128(random, a);
    all_i128(out, a.cast_signed(), b.cast_signed(), c);
    let a = pick64(random).cast_signed() as isize;
    let b = other64(random, a.cast_unsigned() as u64).cast_signed() as isize;
    out.push(bit(a.ct_eq(&b)));
    out.push(bit(a.ct_ne(&b)));
}

/// Every operation on each pair of choices
fn choices(out: &mut Vec<u8>) {
    let mut a = 0;
    while a < 2 {
        let mut b = 0;
        while b < 2 {
            let x = Choice::from(a);
            let y = Choice::from(b);
            out.push(bit(x & y));
            out.push(bit(x | y));
            out.push(bit(x ^ y));
            out.push(bit(!x));
            let mut z = x;
            z &= y;
            out.push(bit(z));
            let mut z = x;
            z |= y;
            out.push(bit(z));
            let mut z = x;
            z ^= y;
            out.push(bit(z));
            out.push(bit(x.ct_eq(&y)));
            out.push(bit(x.ct_ne(&y)));
            out.push(bit(Choice::conditional_select(&x, &y, x ^ y)));
            out.push(bool::from(x) as u8);
            b += 1;
        }
        a += 1;
    }
}

/// Two lists of bytes, equal, or apart in one place or in length
fn slices(random: &mut Random, out: &mut Vec<u8>) {
    let len = (random.next() % 70) as usize;
    let mut a: Vec<u8> = Vec::new();
    let mut i = 0;
    while i < len {
        a.push((random.next() >> 56) as u8);
        i += 1;
    }
    let mut b = a.clone();
    let way = random.next() % 4;
    if way == 1 && len > 0 {
        let at = (random.next() % len as u64) as usize;
        b[at] = b[at].wrapping_add(1 + (random.next() % 255) as u8);
    } else if way == 2 && len > 0 {
        b.pop();
    } else if way == 3 {
        b.push(0);
    }
    out.push(bit(api::bytes_equal(&a, &b)));
    out.push(bit(api::bytes_equal(&b, &a)));
    out.push(bit(api::bytes_equal(&a, &a)));

    let mut w: Vec<u32> = Vec::new();
    let mut v: Vec<u32> = Vec::new();
    i = 0;
    while i < a.len() && i < b.len() {
        w.push(a[i] as u32 * 0x0101_0101);
        v.push(b[i] as u32 * 0x0101_0101);
        i += 1;
    }
    if a.len() != b.len() {
        v.push(7);
    }
    out.push(bit(api::words_equal(&w, &v)));
    out.push(bit(api::words_equal(&w, &w)));

    let x: [u64; 3] = [pick64(random), pick64(random), pick64(random)];
    let mut y = x;
    if way != 0 {
        y[(random.next() % 3) as usize] = pick64(random);
    }
    let c = choice(random.next());
    out.push(bit(api::arrays_equal(&x, &y)));
    let s = <[u64; 3]>::conditional_select(&x, &y, c);
    out.extend_from_slice(&s[0].to_le_bytes());
    out.extend_from_slice(&s[1].to_le_bytes());
    out.extend_from_slice(&s[2].to_le_bytes());
    let p: [u8; 5] = [a.len() as u8, 1, 2, 3, way as u8];
    let q: [u8; 5] = [9, 8, 7, 6, 5];
    out.extend_from_slice(&<[u8; 5]>::conditional_select(&p, &q, c));
    let mut r = p;
    r.conditional_assign(&q, !c);
    out.extend_from_slice(&r);
}

/// Values that may be missing
fn options(random: &mut Random, out: &mut Vec<u8>) {
    let v = pick32(random);
    let w = other32(random, v);
    let x = CtOption::new(v, choice(random.next()));
    let y = CtOption::new(w, choice(random.next()));
    let c = choice(random.next());
    out.push(bit(x.is_some()));
    out.push(bit(x.is_none()));
    out.extend_from_slice(&x.unwrap_or(77).to_le_bytes());
    match api::into_option(x) {
        Some(value) => {
            out.push(1);
            out.extend_from_slice(&value.to_le_bytes());
        }
        None => out.push(0),
    }
    out.push(bit(x.ct_eq(&y)));
    out.push(bit(y.ct_eq(&x)));
    out.push(bit(x.ct_eq(&x)));
    out.push(bit(x.ct_ne(&y)));
    let z = CtOption::conditional_select(&x, &y, c);
    out.push(bit(z.is_some()));
    out.extend_from_slice(&z.unwrap_or(5).to_le_bytes());
}
