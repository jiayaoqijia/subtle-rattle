# Security

**Don't use this library in production.** It is a research project, nobody has audited it, and only the newest commit on
`main` gets fixes.

**Nothing is proved about time.** The point of `subtle` is that the time of a comparison or a choice doesn't depend on
the values. Here the source has no branch, early end or address that depends on them, but whether the compiled code
takes the same time for every value is neither proved nor measured. Rattle's compiler, LLVM and the processor are free
to differ. The proofs are about the values only.

## Report a bug

Please report security bugs [privately on GitHub](https://github.com/jiayaoqijia/subtle-rattle/security/advisories/new),
and not in a public issue. Say which commit you used, and give the values or the code that shows the bug.

These count as security bugs:

- Undefined behaviour in a program that Rattle has verified, such as a read outside a slice.
- A result that breaks a function's contract, or one that the Rust crate doesn't give.
- A branch, an early end or an address in the source that depends on a value that may be secret, outside the two
  places that the README names.
- A contract that is proved but says the wrong thing or too little, or a proof that rests on an axiom.

These are known, so they need no report:

- Differences in time in the compiled code.
- Slices of different lengths compare at once, as in the crate: lengths are taken to be public.
- `Option::from` of a `CtOption` branches on whether the value is there, as in the crate.
- A program can end because it has no stack or heap left.

[RustSec](https://rustsec.org)'s advisory database has no advisory for the Rust crate `subtle` (looked up on
2026-12-23).

Bugs in the compiler, the proof checker or the standard library belong to
[Rattle](https://github.com/anthropics/rattle).
