---
name: subtle-rattle
description: "Use subtle-rattle, the crate subtle 2.6.1 with proofs, for Rattle: Choice, ConstantTimeEq, ConditionallySelectable, ConstantTimeGreater, ConstantTimeLess and CtOption, computed by masks. Use when Rattle code (.rt files) compares secrets such as tags, keys or passwords without branches, chooses between values by a Choice, reads a table without an address that shows the index, when porting Rust code that uses the `subtle` crate, or when a proof has to rest on what such a comparison gives."
license: GPL-3.0-only
---

# subtle-rattle

The comparisons and choices of the Rust crate `subtle` 2.6.1, computed by masks. Their contracts say the value each
gives, so your proofs can build on them.

Before you use it, know what it doesn't give:

- **Nothing is proved or measured about time.** The source has no branch, early end or address that depends on the
  values, but the compiled code isn't checked. Tell the user so whenever the values are secrets.
- Two places branch, as in the crate: slices of different lengths compare at once (lengths are taken to be public),
  and `Option::from` of a `CtOption` branches on whether the value is there.
- **Not here:** the impls for `Ordering`, `ConditionallyNegatable`, `BlackBox`, and `map`, `and_then`, `or_else`,
  `unwrap_or_else` and `into_option` of `CtOption`.
- This is research code that nobody has audited.

## Set up

Rattle builds on x86-64 Linux only. On another system, work in a Linux machine that has a built checkout of
[Rattle](https://github.com/anthropics/rattle). This library is proved with Rattle's commit `3237c1496`.

1. Look for a checkout of `subtle-rattle`. If there is none, clone `https://github.com/jiayaoqijia/subtle-rattle.git`
   beside the project.
2. Add this to the project's `MODULE.bazel`, with the real paths. Every module has to use the same `rattle`.

   ```starlark
   bazel_dep(name = "rattle")
   local_path_override(module_name = "rattle", path = "../rattle/rattle")

   bazel_dep(name = "subtle_rattle")
   local_path_override(module_name = "subtle_rattle", path = "../subtle-rattle")
   ```

3. Add `"@subtle_rattle//subtle"` to the `deps` of the target in `BUILD.bazel`, beside `"@rattle//library/std"`.

[`example`](../../example) is a whole program with contracts. Copy from it, since every build of the library checks it.

## Call it

```rattle
use subtle::{Choice, ConditionallySelectable, ConstantTimeEq, ConstantTimeGreater, ConstantTimeLess, CtOption};

let same: bool = bool::from(expected.ct_eq(got));        // [u8; 16], &[u8], integers, Choice, CtOption
let bigger = u64::conditional_select(&b, &a, a.ct_gt(&b)); // a if a > b, else b
x.conditional_assign(&y, choice);                        // x = y if choice
let found = CtOption::new(value, i.ct_lt(&n));           // Some value if i < n
let v = found.unwrap_or(0);
```

Differences from the crate: `Choice::from(u8)` keeps the lowest bit; `unwrap` and `expect` need a proof that the
value is there; `ConstantTimeEq` is for `&[T]` and `[T; N]`; `ct_gt` and `ct_lt` are for `u8` to `u128`.

## Prove with it

A contract sees a `Choice` as a `Bool`, an integer as its number, a slice or an array as a list, and a `CtOption<T>`
as an `Option T`.

| After | The fact is |
|:--|:--|
| `a.ct_eq(&b)` | `(result ≡ true) ↔ (a.now ≡ b.now)` |
| `a.ct_gt(&b)` | `(result ≡ true) ↔ (b < a)`, through the trait's ghost `greater` |
| `a.ct_lt(&b)` | `(result ≡ true) ↔ (¬ (b < a) × (a ≢ b))` |
| `T::conditional_select(&a, &b, c)` | `result ≡ cond c b.now a.now` |
| `x.conditional_assign(&y, c)` | `x.new ≡ cond c y.now x.old` |
| `CtOption::new(v, c)` | `result ≡ cond c (Some v) None` |
| `o.unwrap_or(d)` | `result ≡ specs.value_or o d` |
| `bool::from(c)`, `c.unwrap_u8()` | the same `Bool`, and `cond c 1 0` |
| `c & d`, `c \| d`, `!c` | `c && d`, `c \|\| d`, `not c` |

Rattle's default tactic joins these facts by itself in most proofs. The example's three functions, a tag check, a
maximum and a table lookup with a loop invariant, need no lemma at all:

```rattle
#[total]
pub fn larger(a: u64, b: u64) -> u64
    ensures { result ≡ max a b }
{
    u64::conditional_select(&b, &a, a.ct_gt(&b))
}
```

## Check your work

- `bazel run //PACKAGE:NAME.dev` lists open goals in seconds to minutes, but gives no verdict. Only `bazel build` with
  exit status 0 does.
- The first build also checks Rattle's standard library, which takes about half an hour on 8 cores.
- If a goal stays open, strengthen an invariant or add a lemma. Don't weaken a contract, and don't use `unproved`,
  `proved = False` or an axiom, because then the proof says nothing.
- Don't write `if` on a `Choice` or a secret: that is the branch the library is there to avoid. Use
  `conditional_select`.
- Rattle's own `rattle` and `antt` skills explain contracts, invariants and tactics.

## License

The library is under GPL-3.0. Tell the user if their project isn't under a compatible license, because a program that
contains the library can then not be distributed.
