# What the proofs show

Rattle checks a proof about each program that it builds. This page says what the proofs here claim, what they rest on
and what they leave open. Rattle's own [threat
model](https://github.com/anthropics/rattle/blob/3237c1496bb7566637d2bacf51c67d8c984d4e56/rattle/docs/THREAT_MODEL.md)
has the details.

## What is proved

A contract sees a `Choice` as a `Bool`, an integer as its number, a slice or an array as a list, and a `CtOption<T>`
as an `Option T`.

- `Choice` holds 0 or 1, always. `&`, `|`, `^` and `!`, and their assigning forms, are `&&`, `||`, "one of the two"
  and `not`. `From<u8>` takes the lowest bit, `unwrap_u8` gives 1 or 0, and `bool::from` the same `Bool`.
- `ct_eq` is true exactly when the two values are equal: for every integer type, `Choice`, slices and arrays of any
  type with `ConstantTimeEq`, and `CtOption`. `ct_ne` is its negation.
- `conditional_select(a, b, choice)` is `b` when `choice` is true and `a` when it is false: for every integer type but
  `usize` and `isize`, `Choice`, arrays and `CtOption`. `conditional_assign` and `conditional_swap` follow.
- `ct_gt` is true exactly when the first number is greater, and `ct_lt` exactly when it is less, for `u8` to `u128`.
- `CtOption::new(value, choice)` is `Some value` or `None`, as `choice` says. `is_some`, `is_none`, `unwrap_or` and
  `Option::from` say the same. `unwrap` and `expect` require a proof that the value is there.

**The functions never panic, and always end.**

**Every program that Bazel builds here has no undefined behaviour, whatever its input.** Those are the ones in
`example`, `tests/vector_test` and `bench`. None reads or writes out of bounds, or uses freed or uninitialised memory.

- The proof covers a program with every crate below it, and with Rattle's standard library.
- It reaches down to the x86-64 executable.
- No crate uses `unsafe` or calls foreign code. None sets `proved = False`, lists modules as `unproved` or adds an
  axiom.

## What is not proved

| Question | What there is instead |
|:--|:--|
| Does the time depend on the values? | **Not proved, and not measured.** The source has no branch, early end or address that depends on them, but for two places named in the README. What the compiler makes of it is not checked |
| Does it behave as the Rust crate does? | 20,000 cases and 30 checks from the crate's own tests give the same results. The contracts say nothing of the crate |
| `Ordering`, `ConditionallyNegatable`, `BlackBox`, and `map`, `and_then`, `or_else` and `unwrap_or_else` of `CtOption` | Not here |
| Is it fast? | [Benchmarks](README.md#benchmarks), and nothing is proved |
| Can a program run out of memory or stack? | Nothing. Either one ends the program, and the theorem allows that |

## What the proofs rest on

- **The contracts.** A proof shows that the code does what they say, not that they say what you want.
- **AnTT**, which checks the proofs. It is new.
- **Rattle's front end**, which turns the source into the form that the proofs are about. It isn't proved correct, and
  is known to compile some programs wrongly. Such a program still gets its proof, but of something other than what the
  source says. The tests run a program that was proved, so they would show a wrong result.
- **The definitions of the language**: what that form means, the logic, and the contracts of the standard library.
- **The machine model**: an x86-64-v3 processor and Linux, as Rattle describes them.
- **The build**: Rattle's own executable, Bazel and its caches.

## Known problems

- Rattle is a research preview. Its authors list known holes, such as stale proof caches, and expect more.
- The proofs were checked with commit `3237c1496` of Rattle only, and on one kind of machine.
- The last check used Bazel's disk cache from earlier builds.

## Check it yourself

The [quickstart](README.md#quickstart) has the steps. Trust Bazel's exit status: `bazel build //...` ends with 0 only
if every proof was accepted. If any axiom was used, Rattle prints it and lists it in `NAME.verdict.axioms`. There
should be none.
