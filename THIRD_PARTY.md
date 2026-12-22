# Third-party sources

What is new here is under the [GNU General Public License, version 3](LICENSE). This page lists what comes from
elsewhere, and whose terms still hold for it.

## subtle

The interface, the names, the doc comments' meaning and most of the ways the code computes come from the Rust crate
[`subtle`](https://github.com/dalek-cryptography/subtle) 2.6.1, by Isis Agora Lovecruft and Henry de Valence, under the
3-clause BSD license. Its text is in [`licenses/subtle/LICENSE`](licenses/subtle/LICENSE), and its terms still hold
for what was taken.

| Files | Follow |
|:--|:--|
| `subtle/src/choice.rt` | `Choice` and its operators, and `black_box` in `From<u8>` |
| `subtle/src/eq.rt` | `ConstantTimeEq`, the equality of integers by `(x \| -x) >> (bits - 1)`, and of slices |
| `subtle/src/select.rt` | `ConditionallySelectable`, by the mask `a ^ (mask & (a ^ b))`, and its impl for arrays |
| `subtle/src/option.rt` | `CtOption` |
| `subtle/src/order.rt` | `ConstantTimeGreater` and `ConstantTimeLess`, with another formula for `>` (see README.md) |
| `tests/vector_test/src/published.rs` | The values of the crate's own tests, `tests/mod.rs` |

## highway-rattle, sm3-rattle and sha1-rattle

By the same author, under the GNU General Public License, version 3. This repository started as a copy of
highway-rattle, and the tests, the benchmark and the layout of the pages are adapted from those ports, with their
copyright lines.
