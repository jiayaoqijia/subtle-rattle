<p align="center">
  <img src="docs/logo.svg" width="112" alt="" />
</p>

<h1 align="center">subtle-rattle</h1>

<p align="center">
  <strong>Comparisons and choices by masks, with the values they give proved</strong>
  <br />
  The Rust crate <a href="https://github.com/dalek-cryptography/subtle"><code>subtle</code></a> rewritten in <a href="https://github.com/anthropics/rattle">Rattle</a>
</p>

<p align="center">
  <a href="#formal-verification"><img src="https://img.shields.io/badge/proofs-machine--checked-brightgreen" alt="proofs: machine-checked" /></a>
  <img src="https://img.shields.io/badge/unsafe-none-brightgreen" alt="unsafe: none" />
  <img src="https://img.shields.io/badge/axioms-none-brightgreen" alt="axioms: none" />
  <a href="#tests"><img src="https://img.shields.io/badge/tested%20against%20subtle%202.6.1-20%2C000%20cases-blue" alt="tested against subtle 2.6.1: 20,000 cases" /></a>
  <a href="#what-the-proofs-rest-on"><img src="https://img.shields.io/badge/constant%20time-not%20proved-red" alt="constant time: not proved" /></a>
</p>

<p align="center">
  <a href="https://github.com/anthropics/rattle/tree/3237c1496bb7566637d2bacf51c67d8c984d4e56"><img src="https://img.shields.io/badge/Rattle-3237c1496-blue?logo=anthropic&amp;logoColor=white" alt="Rattle: 3237c1496" /></a>
  <a href="https://github.com/dalek-cryptography/subtle"><img src="https://img.shields.io/badge/port%20of-subtle-dea584?logo=rust&amp;logoColor=white" alt="port of: subtle" /></a>
  <img src="https://img.shields.io/badge/platform-x86--64%20Linux-555555?logo=linux&amp;logoColor=white" alt="platform: x86-64 Linux" />
  <a href="#use-it-with-an-ai-model"><img src="https://img.shields.io/badge/AI%20skill-included-d97757?logo=claude&amp;logoColor=white" alt="AI skill: included" /></a>
  <a href="LICENSE"><img src="https://img.shields.io/badge/license-GPL--3.0-a42e2b?logo=gnu&amp;logoColor=white" alt="license: GPL-3.0" /></a>
</p>

<p align="center">
  <a href="#quickstart">Quickstart</a> &middot;
  <a href="#formal-verification">Formal verification</a> &middot;
  <a href="#what-it-took">What it took</a> &middot;
  <a href="#design">Design</a> &middot;
  <a href="#api">API</a> &middot;
  <a href="#tests">Tests</a> &middot;
  <a href="#benchmarks">Benchmarks</a> &middot;
  <a href="#use-it-with-an-ai-model">AI skill</a> &middot;
  <a href="#faq">FAQ</a>
</p>

---

> [!WARNING]
> **This is a research project, and it isn't ready for production.** Rattle is itself a research preview, and
> nobody has audited this code for security. The interface may change without notice.

> [!CAUTION]
> **Nothing is proved or measured about time.** The point of `subtle` is that the time of a comparison doesn't depend
> on the secret values. Here that holds for the source: no branch, early end or address depends on them, but for the
> two places under [Design](#design). Whether the compiled code takes the same time is neither proved nor measured.

> [!IMPORTANT]
> **Proved:** every function gives the value it should, for every input: `ct_eq` is true exactly when the values are
> equal, `ct_gt` and `ct_lt` exactly when the first is greater or less, `conditional_select` gives the value that the
> `Choice` names, and `CtOption` is an `Option`. **Only tested:** that the results are the crate's, in 20,000 cases and
> 30 checks from its own tests. **Missing:** `Ordering`, `ConditionallyNegatable`, `BlackBox`, and `map`, `and_then`,
> `or_else` and `unwrap_or_else` of `CtOption`. **Limits:** nothing about time, and **comparing slices is about 1.5
> times slower than the crate**, while one number is as fast or faster; see [Benchmarks](#benchmarks).

`subtle` is the crate that Rust's cryptography uses to compare and choose without branches. A `Choice` is a byte that
holds 0 or 1, and the traits compare, order and choose by masks of it. This library has the crate's interface, and its
contracts say what each value is, so a proof can rest on them.

```rust
use subtle::{Choice, ConditionallySelectable, ConstantTimeEq, ConstantTimeGreater};

let tag: [u8; 16] = [7; 16];
assert!(bool::from(tag.ct_eq(&tag)));
assert!(5u64.ct_gt(&3).unwrap_u8() == 1);
assert!(u64::conditional_select(&10, &20, Choice::from(1)) == 20);
```

| Claim | Basis |
|:--|:--|
| `ct_eq` and `ct_ne` say whether two integers, slices, arrays, `Choice`s or `CtOption`s are equal | **Proved** |
| `ct_gt` and `ct_lt` say how two unsigned integers compare, up to `u128` | **Proved** |
| `conditional_select`, `conditional_assign` and `conditional_swap` take the value that the `Choice` names | **Proved** |
| `CtOption` behaves as an `Option`, and `unwrap` needs a proof that the value is there | **Proved** |
| Nothing reads or writes memory that it shouldn't, and no call panics | **Proved**, for every input |
| The source has no branch, early end or address that depends on a value, but where [Design](#design) says | **Read**, not proved |
| It gives the same results as the Rust crate, in 20,000 cases, and passes 30 checks from the crate's tests | **Tested** |
| The compiled code takes the same time for every value | **No claim** |

**Related work.** The crate is from the [dalek-cryptography](https://github.com/dalek-cryptography) project, and
follows Go's `crypto/subtle`. Tools such as [ct-verif](https://github.com/imdea-software/verifying-constant-time) and
Binsec/Rel check constant time on compiled code, which nothing here does. This port proves the values.

## Features

- **The interface of `subtle` 2.6.1**: `Choice`, `ConstantTimeEq`, `ConditionallySelectable`, `ConstantTimeGreater`,
  `ConstantTimeLess` and `CtOption`, for the same types.
- **Contracts that say the value**, so a proof can say that a tag check is equality, or a lookup the entry.
- **Masks only** in the source, and `black_box` in `Choice::from`, as the crate has.
- **No `unsafe`.**

## Quickstart

You need x86-64 Linux, gcc, Python 3, Rust and [Bazelisk](https://bazel.build/install/bazelisk), installed as `bazel`.
Rattle has no package manager and no binary release, so build its compiler from source first. That takes four to six
hours, needs [rustup](https://rustup.rs) and 32 GiB of memory, and has to be done once. Rattle's
[README](https://github.com/anthropics/rattle/blob/3237c1496bb7566637d2bacf51c67d8c984d4e56/rattle/README.md#building-from-source)
says more. Then, from a folder that has the checkout `rattle` built in it:

```bash
git clone https://github.com/jiayaoqijia/subtle-rattle.git
cd subtle-rattle

# Check every proof, and run the example
bazel build //...
bazel run //example

# Write the test cases with the Rust crate, and replay them with the proved program
(cd tests/oracle && cargo run --release -- ../vectors/subtle.txt)
bazel run //tests/vector_test -- $PWD/tests/vectors/subtle.txt

# Time it, here and in Rust
bazel run //bench
(cd bench/rust && cargo run --release)
```

The first build also checks the proofs of Rattle's standard library, which took about half an hour on 8 cores. This
library's own proofs take a few minutes more.

### In your own project

Add both modules to your `MODULE.bazel`, with the paths of your checkouts:

```starlark
bazel_dep(name = "rattle")
local_path_override(module_name = "rattle", path = "../rattle/rattle")

bazel_dep(name = "subtle_rattle")
local_path_override(module_name = "subtle_rattle", path = "../subtle-rattle")
```

and depend on the library in your `BUILD.bazel`:

```starlark
load("@rattle//bazel:rules.bzl", "rattle_binary")

rattle_binary(
    name = "app",
    deps = [
        "@rattle//library/std",
        "@subtle_rattle//subtle",
    ],
)
```

## Formal verification

`bazel build` checks the proof of every contract, and makes no executable if one fails. A contract sees a `Choice` as
a `Bool`, an integer as its number, a slice or an array as a list, and a `CtOption<T>` as an `Option T`. These are the
main ones, from [`subtle/src`](subtle/src):

```
-- ConstantTimeEq
fn ct_eq(&self, other: &Self) -> Choice        ensures { (result ≡ true) ↔ (self.now ≡ other.now) }

-- ConditionallySelectable
fn conditional_select(a: &Self, b: &Self, choice: Choice) -> Self
                                               ensures { result ≡ cond choice b.now a.now }

-- ConstantTimeGreater, where `greater` is `λ x y. y < x` for the integers
fn ct_gt(&self, other: &Self) -> Choice        ensures { (result ≡ true) ↔ greater self.now other.now }

-- CtOption
fn new(value: T, is_some: Choice) -> CtOption<T>   ensures { result ≡ cond is_some (Some value) None }
fn unwrap_or(self, def: T) -> T                    ensures { result ≡ specs.value_or self def }
```

```mermaid
flowchart LR
    src["<b>subtle/src</b><br/>code with contracts"] --> rattle["<b>rattle</b><br/>the compiler"]
    specs["<b>subtle/specs</b><br/>a few definitions"] --> rattle
    rattle --> goals["proof goals"]
    goals --> antt{"<b>AnTT</b><br/>the proof checker"}
    proofs["<b>subtle/proofs</b><br/>answers to the goals"] --> antt
    antt -- "each goal is proved" --> exe["x86-64 executable"]
    antt -- "a goal is open" --> stop["no executable"]
    classDef good fill:#d3f9d8,stroke:#2b8a3e,color:#1b1b1b
    classDef bad fill:#ffe3e3,stroke:#c92a2a,color:#1b1b1b
    class exe good
    class stop bad
```

### What is proved

| Part | Promise |
|:--|:--|
| `Choice` | Holds 0 or 1. `&`, `\|`, `^`, `!` and their assigning forms are the operations on `Bool`. `From<u8>` takes the lowest bit |
| `ct_eq`, `ct_ne` | Equality, for `u8` to `u128`, `i8` to `i128`, `usize`, `isize`, `Choice`, `&[T]`, `[T; N]` and `CtOption<T>` |
| `conditional_select`, `conditional_assign`, `conditional_swap` | The value that the `Choice` names, for `u8` to `u128`, `i8` to `i128`, `Choice`, `[T; N]` and `CtOption<T>` |
| `ct_gt`, `ct_lt` | `>` and `<`, for `u8` to `u128` |
| `CtOption` | `new`, `is_some`, `is_none`, `unwrap_or`, `Option::from`; `unwrap` and `expect` require that the value is there |

The [example](example/src/main.rt) proves three functions from these contracts and no proof of its own: a check of a
16-byte tag that is true exactly when the tags are equal, the larger of two numbers chosen by a mask, and a lookup
that reads every entry of a table and gives `Some` of the one asked for, or `None`.

### What the proofs rest on

> [!NOTE]
> Formal verification is never absolute. It moves the trust from the code to a smaller set of things.

- **The contracts.** A proof shows that the code does what they say, not that they say what you want. Read the
  contracts of the functions that you use.
- **Rattle.** The proof is as good as AnTT's checker, the front end that reads the source, the contracts of the
  standard library, and the model of the processor and of Linux. Rattle's [threat model](https://github.com/anthropics/rattle/blob/3237c1496bb7566637d2bacf51c67d8c984d4e56/rattle/docs/THREAT_MODEL.md)
  lists these, with the holes that are known.
- **The whole program.** Rattle gives its guarantee to an executable, and the contracts of a library hold in one that
  it has verified. [`tests/vector_test`](tests/vector_test) is such a program.

**Nothing is proved about time.** The source computes with masks, but the compiler and the processor are free to
branch where the source doesn't, and nothing here checks the machine code. A program can still end because it has no
stack or heap left.

[SOUNDNESS.md](SOUNDNESS.md) has the whole list.

## What it took

Lines, without comments and blank ones:

| Code | Contracts and specification | Proofs |
|--:|--:|--:|
| 319 | 46 | 519 |

Most goals close by Rattle's default tactic. The proofs by hand are on bits: for each width, that
`(x | -x) >> (bits - 1)` is 0 exactly when `x` is 0, and that the mask `a ^ (mask & (a ^ b))` gives `a` or `b`. The
loops over slices and arrays take the rest, each with an invariant on the part already compared or chosen, and so does
`ct_gt` of `u128`, which joins the comparisons of its halves.

## Design

A `Choice` is a struct of one byte, with a ghost field that says it is 0 or 1. Equality of two integers takes
`x = a ^ b`, then the top bit of `x | x.wrapping_neg()`, which is 1 exactly when `x` isn't 0. A choice turns the
`Choice` into a mask of all ones or all zeros, and takes `a ^ (mask & (a ^ b))`. Signed integers go through the
unsigned ones of their width, by `cast_unsigned` and `cast_signed`. Slices and arrays compare or choose element by
element, and `CtOption` is a value with a `Choice` of whether it is there.

Two places branch, as in the crate: **slices of different lengths** compare as unequal at once, because lengths are
taken to be public, and **`Option::from` of a `CtOption`** branches on whether the value is there, which is what an
`Option` has to show. Neither can be written with masks, and both are trait methods whose names the crate fixes.

### What differs from the crate

- **`ct_gt`** takes the top bit of `other - self` in 128 bits for `u8` to `u64`, and joins the comparisons of the halves
  for `u128`. The crate smears the bits of `self & !other` to the right. Both have no branch, and give the same results.
- **`Choice::from(u8)`** keeps the lowest bit. The crate keeps the whole byte, and checks only in debug builds that it
  is 0 or 1.
- **`unwrap` and `expect`** of `CtOption` require a proof that the value is there, where the crate panics. A program
  that can't show that uses `unwrap_or`.
- **`ConstantTimeEq` for `[T]`** is for `&[T]` here, since Rattle has no impl for unsized types, and there is one for
  `[T; N]` too, which the crate lacks.

## API

| Part | Available |
|:--|:--|
| `Choice` | `unwrap_u8`, `From<u8>`, `bool::from`, `&`, `\|`, `^`, `!`, `&=`, `\|=`, `^=`, `Clone`, `Copy` |
| `ConstantTimeEq` | `ct_eq`, `ct_ne`, for the integers, `&[T]`, `[T; N]`, `Choice` and `CtOption<T>` |
| `ConditionallySelectable` | `conditional_select`, `conditional_assign`, `conditional_swap`, for `u8` to `u128`, `i8` to `i128`, `Choice`, `[T; N]` and `CtOption<T>` |
| `ConstantTimeGreater`, `ConstantTimeLess` | `ct_gt`, `ct_lt`, for `u8` to `u128` |
| `CtOption<T>` | `new`, `is_some`, `is_none`, `unwrap`, `expect`, `unwrap_or`, `Option::from`, `Clone`, `Copy` |

### What is missing

- The impls for `std::cmp::Ordering`, `ConditionallyNegatable` and `BlackBox`.
- `map`, `and_then`, `or_else`, `unwrap_or_else` and `into_option` of `CtOption`, and `Debug` everywhere.

## Use it with an AI model

[`skills/subtle-rattle`](skills/subtle-rattle/SKILL.md) is a skill for Claude Code and other tools that read
[Agent Skills](https://agentskills.io). It tells the model how to add the library to a project, what each function
promises, what the library doesn't promise, and how to use the contracts in a proof. In Claude Code:

```
/plugin marketplace add jiayaoqijia/subtle-rattle
/plugin install subtle-rattle@subtle-rattle
```

Or copy the folder into your tool's folder of skills:

```bash
cp -r skills/subtle-rattle ~/.claude/skills/
```

Then ask for what you need, for example:

> Check a 16-byte authentication tag without a branch on its bytes, and prove that the check is true exactly when the
> tags are equal.

Rattle's own [two skills](https://github.com/anthropics/rattle/tree/3237c1496bb7566637d2bacf51c67d8c984d4e56/skills)
help with the language and its proofs, so install them too.

## Layout

| Folder | Contents |
|:--|:--|
| [`subtle/src`](subtle/src) | The code, with its contracts |
| [`subtle/specs`](subtle/specs) | The few definitions that the contracts use |
| [`subtle/proofs`](subtle/proofs) | The proofs |
| [`example`](example) | A small program with contracts, to start from |
| [`skills`](skills) | The [skill for AI models](#use-it-with-an-ai-model) |
| [`tests/oracle`](tests/oracle) | A Rust program that writes test cases with the Rust crate |
| [`tests/vector_test`](tests/vector_test) | The proved program that replays them |
| [`bench`](bench) | The benchmarks, here and in Rust |

## Tests

The proved program computes 20,000 cases, and compares each with what the Rust crate 2.6.1 gives. Each case has 16
draws of one kind: pairs of every unsigned integer type, with `ct_eq`, `ct_ne`, `ct_gt` and `ct_lt` both ways and each
choice; the same for the signed types; every operation on every pair of `Choice`s; slices of up to 70 bytes and of
words that are equal, or differ in one byte or in length, and arrays chosen and compared; and `CtOption`s that hold a
value or not. The numbers are 0, 1, the largest, the middle ones and random, and the second of a pair is often equal
to the first or next to it.

The same program checks 30 values from the crate's own tests, `tests/mod.rs`. The [quickstart](#quickstart) has the
commands.

<details>
<summary><b>Twenty planted bugs, and the build refused each of them</b></summary>

A contract can be proved and still say too little. As a check on that, these bugs were planted one at a time. For each,
the build's log shows a goal that stays open, not only a name that went missing:

- `Choice::from` keeps two bits
- `!` of a `Choice` leaves the value as it is
- `&` of two `Choice`s is an or
- `ct_eq` of two `Choice`s lacks its `!`
- `ct_eq` of integers takes the second bit from the top
- slices of different lengths are equal
- each element of a slice is compared with the first of the other
- `conditional_select` of integers starts from `b`, not `a`
- `conditional_select` of signed integers swaps `a` and `b`
- `conditional_assign` assigns when the choice is false
- `conditional_swap` keeps `b`
- `conditional_select` of arrays takes `a` twice
- `ct_gt` subtracts the other way
- `ct_gt` of `u128` lets the low halves decide alone
- `ct_lt` counts equal numbers as less
- `ct_eq` of `CtOption` finds two missing values different
- `unwrap_or` gives the default when there is a value
- `is_none` is `is_some`
- `Option::from` of a `CtOption` gives the value when it is missing
- `conditional_select` of `CtOption`s takes the presence from `a`

For six of them, those of `Choice::from`, integer equality and choice, slices, arrays and `u128`, a proof written by
hand no longer fits the code, so it was removed for the bug, and the log shows the goal that is left. One more change
was accepted, and rightly: `ct_gt` reading bit 126 of `other - self` instead of 127. Both numbers are below 2^64, so
when the subtraction wraps both bits are set, and the result is the same.

</details>

## Benchmarks

The lower the better. `Rust` is `subtle` 2.6.1, compiled by rustc 1.97 with LTO, and the last column has AVX2 for the
whole program.

| What | This crate | Rust | Rust with AVX2 |
|:--|--:|--:|--:|
| `ct_eq` of two slices, 16 bytes | 38.0 ns | 33.4 ns | 32.9 ns |
| `ct_eq` of two slices, 32 bytes | 74.1 ns | 57.6 ns | 65.7 ns |
| `ct_eq` of two slices, 1 KiB | 2.32 µs | 1.56 µs | 1.56 µs |
| `ct_eq` of two slices, 4 KiB | 9.27 µs | 6.21 µs | 6.90 µs |
| `ct_eq` of `u64` | 1.95 ns | 3.14 ns | 1.92 ns |
| `ct_gt` of `u64` | 1.67 ns | 9.77 ns | 6.71 ns |
| `ct_lt` of `u64` | 3.75 ns | 19.5 ns | 13.1 ns |
| `conditional_select` of `u64` | 1.70 ns | 1.90 ns | 1.55 ns |
| `ct_gt` of `u128` | 3.77 ns | 13.3 ns | 13.3 ns |
| `conditional_select` of `[u64; 32]` | 35.0 ns | 27.2 ns | 14.2 ns |
| `CtOption<u64>`, `new` and `unwrap_or` | 1.69 ns | 1.51 ns | 1.53 ns |

**Comparing slices is about 1.5 times slower than the crate, and so is choosing an array without AVX2.** Both spend
most of the time in `black_box`, once for each element, which keeps the compiler from seeing the `Choice`. `ct_gt` and
`ct_lt` are faster here, because the formula has fewer steps than the crate's. Without `black_box`, this port compared
4 KiB in 0.41 µs, 15 times faster than the crate, but then nothing stops the compiler from turning the masks back into
branches.

These are the best of 5 runs, on a shared cloud machine that was busy (Intel Xeon at 2.2 GHz), so small
differences mean little: the same Rust code ran twice as fast in one set of runs as in another. `bazel run //bench` and
`cargo run --release` in `bench/rust` time the same source.

## FAQ

### Can I use it for cryptography?

Not yet. It is research code that nobody has audited, and the property that matters most, the time, isn't proved or
measured. What is proved is that each comparison and choice gives the right value.

### Why isn't constant time proved?

Rattle proves what a program computes, and has no model of time. The source here has no branch on the values, but the
compiled code could still have one, and nothing checks it. A tool that reads the machine code would have to.

### Is it ready for production?

No. Rattle is a research preview, and this code has had no security audit and has no users yet.

### Can I use it from Rust or C?

No. Rattle looks like Rust, but it's a language of its own, and there is no C interface. Use `subtle` there.

### Do I have to read the proofs?

No. Each build checks them, and refuses a proof with a hole or with an axiom that the build file doesn't list. None
is listed here. Read the contracts in `src`.

### What happens if I change the code?

The build fails until the proofs fit again. `bazel run //subtle:subtle.dev` is faster than a build and lists the goals
that are open, but it gives no verdict.

### Why is there no CI badge?

There is no CI. Checking the proofs needs a large machine, so each version is built and tested on a Linux machine
before it is pushed.

## Security

Nobody has audited this code. If you think that you have found a security bug in it, please report it
[privately](https://github.com/jiayaoqijia/subtle-rattle/security/advisories/new), and not in a public issue.
[SECURITY.md](SECURITY.md) says what counts as one. A contract that is proved but says the wrong thing does.

## Contributing

Issues and pull requests are welcome. [CONTRIBUTING.md](CONTRIBUTING.md) says what a change needs.

## License and credits

subtle-rattle is free software under the [GNU General Public License, version 3](LICENSE). You may use, study, change
and share it. If you distribute a program that contains it, that program has to be under a compatible license, with
its source.

The interface and the ways of computing follow [`subtle`](https://github.com/dalek-cryptography/subtle) by Isis Agora
Lovecruft and Henry de Valence, under the 3-clause BSD license, whose text is in
[`licenses/subtle`](licenses/subtle/LICENSE). Neither has a part in this port. [THIRD_PARTY.md](THIRD_PARTY.md) says
what comes from where.

The layout of this page follows [mlkem-native](https://github.com/pq-code-package/mlkem-native) and
[ETH2030](https://github.com/alt-research/eth2030).
