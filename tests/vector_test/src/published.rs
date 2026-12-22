// Copyright 2026 The subtle-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

// The values of the crate's own tests, `tests/mod.rs` of subtle 2.6.1, that need no random numbers.

use subtle::{Choice, ConditionallySelectable, ConstantTimeEq, ConstantTimeGreater, ConstantTimeLess, CtOption};

/// How many checks failed, and how many there are
pub fn check() -> (u32, u32) {
    let mut wrong = 0;
    let mut all = 0;
    let mut see = |right: bool| {
        all += 1;
        if !right {
            wrong += 1;
        }
    };

    // slices_equal
    let a: [u8; 8] = [1, 2, 3, 4, 5, 6, 7, 8];
    let b: [u8; 8] = [1, 2, 3, 4, 4, 3, 2, 1];
    let c: [u8; 16] = [0; 16];
    see((&a[..]).ct_eq(&&a[..]).unwrap_u8() == 1);
    see((&a[..]).ct_eq(&&b[..]).unwrap_u8() == 0);
    see((&a[..]).ct_eq(&&c[..]).unwrap_u8() == 0);

    // conditional_assign_i32 and _i64
    let mut x: i32 = 5;
    x.conditional_assign(&13, Choice::from(0));
    see(x == 5);
    x.conditional_assign(&13, Choice::from(1));
    see(x == 13);
    let mut y: i64 = 2343249123;
    y.conditional_assign(&8723884895, Choice::from(0));
    see(y == 2343249123);
    y.conditional_assign(&8723884895, Choice::from(1));
    see(y == 8723884895);

    // custom_conditional_select_i16
    see(i16::conditional_select(&257, &514, Choice::from(0)) == 257);
    see(i16::conditional_select(&257, &514, Choice::from(1)) == 514);

    // choice_into_bool, conditional_select_choice, choice_equal
    let t = Choice::from(1);
    let f = Choice::from(0);
    see(bool::from(t));
    see(!bool::from(f));
    see(bool::from(Choice::conditional_select(&t, &f, f)));
    see(!bool::from(Choice::conditional_select(&t, &f, t)));
    see(!bool::from(Choice::conditional_select(&f, &t, f)));
    see(bool::from(Choice::conditional_select(&f, &t, t)));
    see(f.ct_eq(&f).unwrap_u8() == 1);
    see(f.ct_eq(&t).unwrap_u8() == 0);
    see(t.ct_eq(&f).unwrap_u8() == 0);
    see(t.ct_eq(&t).unwrap_u8() == 1);

    // test_ctoption, without the closures, and `unwrap_or` for `unwrap`, which here needs a proof that the value is
    // there (the example has one)
    let a = CtOption::new(10u32, Choice::from(1));
    let b = CtOption::new(9u32, Choice::from(1));
    let c = CtOption::new(10u32, Choice::from(0));
    let d = CtOption::new(9u32, Choice::from(0));
    see(bool::from(a.is_some()) && bool::from(!a.is_none()));
    see(bool::from(b.is_some()) && bool::from(!b.is_none()));
    see(bool::from(!c.is_some()) && bool::from(c.is_none()));
    see(bool::from(!d.is_some()) && bool::from(d.is_none()));
    see(a.unwrap_or(0) == 10 && b.unwrap_or(0) == 9);
    see(bool::from(a.ct_eq(&a)) && bool::from(!a.ct_eq(&b)) && bool::from(!a.ct_eq(&c)) && bool::from(!a.ct_eq(&d)));
    see(bool::from(c.ct_eq(&d)));
    see(CtOption::new(1u32, Choice::from(1)).unwrap_or(2) == 1);
    see(CtOption::new(1u32, Choice::from(0)).unwrap_or(2) == 2);

    // less_than_twos_compliment_minmax
    see(1u32.ct_lt(&(2u32.pow(31) - 1)).unwrap_u8() == 1);
    see(5u8.ct_gt(&3).unwrap_u8() == 1 && 3u8.ct_gt(&5).unwrap_u8() == 0 && 3u8.ct_gt(&3).unwrap_u8() == 0);
    (wrong, all)
}
