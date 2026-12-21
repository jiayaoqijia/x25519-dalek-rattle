# Third-party sources

What is new here is under the [GNU General Public License, version 3](LICENSE). This page lists what comes from
elsewhere, and whose terms still hold for it.

## The Rust crate `x25519-dalek`

It is copyright (c) 2017-2021 isis agora lovecruft and (c) 2019-2021 DebugSteven, under the [BSD 3-Clause
license](licenses/x25519-dalek/LICENSE). Their names don't endorse this project.

`x25519_dalek/src/lib.rt` and `keys.rt` follow the interface of version 3.0.0, and what it does. So do
`was_contributory` and `same_key` in `x25519_dalek/specs/Lib.antt`. The code is new.

`tests/oracle` and `bench/rust` depend on the crate, and `cargo` downloads it with the crates that it needs.

## ed25519-dalek-rattle

These files are copies from
[ed25519-dalek-rattle](https://github.com/jiayaoqijia/ed25519-dalek-rattle/tree/602484bb0d1e89a7610787eaef8ea68465e4aa1e)
at commit `602484bb0d1e89a7610787eaef8ea68465e4aa1e`, with small changes. It is under
the same license as this repository, and by the same author.

| Files | What they are |
|:--|:--|
| `x25519_dalek/src/field.rt`, parts of `src/bytes.rt` | Numbers modulo p, and bytes as words |
| `x25519_dalek/specs/Limbs.antt`, `proofs/Field.antt`, `proofs/Powers.antt`, `proofs/Impls.antt`, `proofs/Invariants.antt` | What the limbs stand for, and the proofs about them |
| `x25519_dalek/specs/Lemmas/Power.antt`, `Ring.antt`, `Prime.antt`, `Field.antt`, `Curve.antt`, `Multiples.antt` | Laws of powers and of the field, that p is prime, and the group of edwards25519 |

The rest of the folder is new, above all the ladder and its proofs, and the proof that both sides agree.

## RFC 7748

`x25519_dalek/specs/Lib.antt` writes the procedure of [RFC 7748](https://www.rfc-editor.org/rfc/rfc7748.html) in AnTT,
with the RFC's names. `x25519_dalek/specs/Examples.antt`, `tests/oracle`, the example and the README have keys and
results from its sections 5.2 and 6.1. The RFC is copyright (c) 2016 IETF Trust and the persons identified as the
document authors.

## Wycheproof

`tests/oracle` reads the X25519 tests of [Wycheproof](https://github.com/C2SP/wycheproof), which are under the Apache
License 2.0, from the crate [`wycheproof`](https://crates.io/crates/wycheproof) 0.6.0. `cargo` downloads it, and nothing
of it is in this repository.

## X25519 elsewhere

The [README](README.md) names other projects that have proofs about X25519. Nothing here comes from there.

## Needed to build

[Rattle](https://github.com/anthropics/rattle) and its standard library are under the Apache License 2.0. They aren't
part of this repository, but a program that you build contains parts of them.
