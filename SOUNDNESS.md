# What the proofs show

Rattle checks a proof about each program that it builds. This page says what the proofs here claim, what they rest on
and what they leave open. Rattle's own [threat
model](https://github.com/anthropics/rattle/blob/3237c1496bb7566637d2bacf51c67d8c984d4e56/rattle/docs/THREAT_MODEL.md)
has the details.

## What is proved

**`x25519` gives the bytes of RFC 7748**, for every 32 bytes as the scalar and every 32 bytes as the u-coordinate. The
definition in [`x25519_dalek/specs/Lib.antt`](x25519_dalek/specs/Lib.antt) is the RFC's own procedure: its decoding, its
pseudocode for the Montgomery ladder, and its encoding. A public key is that function of the secret bytes and 9, and
`diffie_hellman` that function of the secret bytes and the other side's bytes.

**Both sides get the same shared secret**, whatever their 32 secret bytes are. This is the law `agreement`, about the
definition alone. Its proof shows that the ladder multiplies a point of the curve, and that the points are a group.

**`was_contributory` is `false` for 32 zero bytes, and only for those.**

**Nothing panics, and every call ends.** No function asks anything of its caller.

**Every program that Bazel builds here has no undefined behaviour, whatever its input.** Those are the ones in
`example`, `tests/vector_test` and `bench`. None reads or writes out of bounds, or uses freed or uninitialised memory.

- The proof covers a program with every crate below it, and with Rattle's standard library.
- It reaches down to the x86-64 executable.
- No crate calls foreign code, sets `proved = False`, lists modules as `unproved` or adds an axiom. None has `unsafe`
  code.

A program of yours that uses the library needs its own build, and gets its own proof.

## What is not proved

| Question | What there is instead |
|:--|:--|
| Does the time depend on the secret key? | Nothing proved and nothing measured. The source has no branch and no place in memory that depends on it, but a compiler can add branches. Nobody has checked the machine code |
| Can power use, faults or other programs on the machine give the key away? | Nothing |
| Is a secret gone after use? | No. Nothing is wiped, and copies may stay on the stack and in registers |
| Is it hard to find the shared secret from the two public keys? | That is what people believe of Curve25519. The proofs are about what is computed |
| Is the secret key hard to guess? | The caller has to bring it |
| Does the definition say what RFC 7748 says? | [`x25519_dalek/specs/Examples.antt`](x25519_dalek/specs/Examples.antt) computes the RFC's examples with it, and the proof checker compares the results. The rest is for a reader to judge |
| What does the ladder compute for a u-coordinate that belongs to no point of the curve? | About half of all numbers belong to the curve's twist. The bytes are still those of the RFC's procedure, but no law says that they are a multiple of a point |
| Which public keys give 32 zero bytes? | No law says that they are just the ones of small order. The tests have them |
| Does it behave as the Rust crate does? | The results are the same in 80,957 cases. The contracts say nothing of the crate |
| Is it fast? | [Benchmarks](README.md#benchmarks), and nothing is proved |
| Can a program run out of memory or stack? | Nothing. Either one ends the program, and the theorem allows that |

## What the proofs rest on

- **The definition and the contracts.** A proof shows that the code does what they say, not that they say what you
  want.
- **AnTT**, which checks the proofs. It is new.
- **Rattle's front end**, which turns the source into the form that the proofs are about. It isn't proved correct, and
  is known to compile some programs wrongly. Such a program still gets its proof, but of something other than what the
  source says. The tests run a program that was proved, so they would show a wrong result.
- **The definitions**: what that form means, the logic, and the contracts of the standard library.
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
