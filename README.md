<p align="center">
  <img src="docs/logo.svg" width="112" alt="" />
</p>

<h1 align="center">x25519-dalek-rattle</h1>

<p align="center">
  <strong>The X25519 key exchange, proved correct</strong>
  <br />
  The Rust crate <a href="https://github.com/dalek-cryptography/curve25519-dalek/tree/main/x25519-dalek"><code>x25519-dalek</code></a>, rewritten in <a href="https://github.com/anthropics/rattle">Rattle</a>
</p>

<p align="center">
  <a href="#formal-verification"><img src="https://img.shields.io/badge/proofs-machine--checked-brightgreen" alt="proofs: machine-checked" /></a>
  <img src="https://img.shields.io/badge/axioms-none-brightgreen" alt="axioms: none" />
  <a href="#tests"><img src="https://img.shields.io/badge/tested%20against%20x25519--dalek%203.0.0-80%2C957%20cases-blue" alt="tested against x25519-dalek 3.0.0: 80,957 cases" /></a>
  <a href="#security"><img src="https://img.shields.io/badge/status-research%2C%20not%20for%20real%20keys-red" alt="status: research, not for real keys" /></a>
</p>

<p align="center">
  <a href="https://github.com/anthropics/rattle/tree/3237c1496bb7566637d2bacf51c67d8c984d4e56"><img src="https://img.shields.io/badge/Rattle-3237c1496-blue?logo=anthropic&amp;logoColor=white" alt="Rattle: 3237c1496" /></a>
  <a href="https://github.com/dalek-cryptography/curve25519-dalek/tree/main/x25519-dalek"><img src="https://img.shields.io/badge/port%20of-x25519--dalek-dea584?logo=rust&amp;logoColor=white" alt="port of: x25519-dalek" /></a>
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

> [!IMPORTANT]
> **Don't use this with real keys. Nothing here is constant-time as far as anybody knows**: no proof covers the time
> that a function takes, nobody has measured it or checked the machine code, and a secret key may leak through it. Keys
> stay in memory after use. This is a research project, Rattle is itself a research preview, and nobody has audited this
> code.
>
> **Only tested, not proved:** that it gives the same results as the Rust crate, in 80,957 cases.
> **Missing:** a generator of random keys, wiping, `Debug`, `Hash` and Serde. See [What is missing](#what-is-missing).

With X25519, two sides that have never met agree on a secret, although everybody can read what they send. Each side
makes a secret key, sends the public key that belongs to it, and computes the shared secret from its own secret key and
the other's public key. The contracts say which bytes each function gives, in the words of
[RFC 7748](https://www.rfc-editor.org/rfc/rfc7748), and a law says that both sides get the same. Each build proves
all of it.

```rust
use x25519_dalek::{PublicKey, StaticSecret};

// These secret keys are from the RFC. Real ones have to come from a generator that nobody can guess.
let alice = StaticSecret::from([
    0x77, 0x07, 0x6d, 0x0a, 0x73, 0x18, 0xa5, 0x7d, 0x3c, 0x16, 0xc1, 0x72, 0x51, 0xb2, 0x66, 0x45, 0xdf, 0x4c, 0x2f,
    0x87, 0xeb, 0xc0, 0x99, 0x2a, 0xb1, 0x77, 0xfb, 0xa5, 0x1d, 0xb9, 0x2c, 0x2a,
]);
let bob = StaticSecret::from([
    0x5d, 0xab, 0x08, 0x7e, 0x62, 0x4a, 0x8a, 0x4b, 0x79, 0xe1, 0x7f, 0x8b, 0x83, 0x80, 0x0e, 0xe6, 0x6f, 0x3b, 0xb1,
    0x29, 0x26, 0x18, 0xb6, 0xfd, 0x1c, 0x2f, 0x8b, 0x27, 0xff, 0x88, 0xe0, 0xeb,
]);

// Each side sends its public key to the other.
let alice_public = PublicKey::from(&alice);
let bob_public = PublicKey::from(&bob);

let for_alice = alice.diffie_hellman(&bob_public);
let for_bob = bob.diffie_hellman(&alice_public);
assert!(for_alice.to_bytes() == for_bob.to_bytes());
assert!(for_alice.was_contributory());
```

| Claim | Basis |
|:--|:--|
| Public keys and shared secrets are the bytes that RFC 7748 defines, for every secret key and every public key | **Proved** |
| Both sides get the same shared secret, for all secret keys | **Proved** |
| A public key is the u-coordinate of a multiple of the base point | **Proved** |
| `was_contributory` is `false` for 32 zero bytes, and only for those | **Proved** |
| No function panics, and every call ends | **Proved** |
| The results are those of the Rust crate | **Tested**, in 80,957 cases |
| The time doesn't depend on the secret key | **No claim.** Neither proved nor measured. See [below](#secrets-and-time) |
| It is hard to find the shared secret without a secret key | **No claim.** People believe that of Curve25519 |
| A shared secret takes 12 % less time than with the Rust crate, or as much if Rust may assume the same processor. **A public key takes about three times as long.** See [below](#benchmarks) | **Measured**, on one machine |

**Related work.** X25519 has been proved before.
[HACL*](https://github.com/hacl-star/hacl-star/tree/f557259007db9933442dde10aa995c1b00bd3446/code/curve25519) has it in
F\*, and [fiat-crypto](https://github.com/mit-plv/fiat-crypto/tree/88d4884b1206953d47654a6d91b0fab7849a4866) generates
field arithmetic with proofs in Coq. In Rattle there are several, each with functions of its own and not the types of
`x25519-dalek`:

- [rattle-seeds](https://github.com/apenugon/rattle-seeds/tree/93962b78623c50eece71e7803cc2682968bd0d36/x25519) proves
  `x25519` and `public_key` equal to a definition from RFC 7748, and has a test for zero.
- [kurokeep-rattle](https://github.com/greglum/kurokeep-rattle/tree/d0c0b38b31634c7415a20875220d88fc6dbc8d2f/crates/x25519)
  proves the same for `x25519` and `public_key`, with four words of 64 bits. Its README says that it doesn't prove that
  both sides agree.
- [rattle-x25519](https://github.com/mikekelly/rattle-x25519/tree/2298630f408c52690fbb888ad4e416020ef838e8) is a port of
  HACL*'s code, proved equal both to HACL*'s definition and to RFC 7748.
- [rattle-crypto](https://github.com/safdafang/rattle-crypto/tree/c3fed3c169c9b2f185ebbb58f5051003135e67b4/x25519) has
  field arithmetic that is proved modulo p. The contract of its `diffie_hellman` says that it reports 32 zero bytes, and
  not which bytes the result has.
- [exograph](https://github.com/bigthonk/exograph/tree/cc8487907e1034a714e8b735fa28572b916014cc/rattle/rt/crates/exo_x25519)
  and [net](https://github.com/robryanx/net/tree/29aeb224cd68fcfb6946cf4069c8ea7ff1cac9a1/crates/x25519) also have
  contracts that state the result by RFC 7748.

A search found more repositories with X25519 in Rattle whose contracts weren't read for this list. No code here comes
from any of them.

## Features

- **Proved against the standard**: [one file](x25519_dalek/specs/Lib.antt) has the RFC's procedure, with its names and
  section numbers. [Another](x25519_dalek/specs/Examples.antt) computes the RFC's examples with it, and the proof
  checker compares the bytes.
- **Both sides agree**: that is a theorem here, down to the group law of the curve and with no axiom.
- **Three kinds of secret keys**, as in the crate. An `EphemeralSecret` is used up by its one key exchange, and the
  compiler makes sure of that.
- **No `panic` and no `unsafe`**, and every call ends.
- **Laws for your own proofs**, such as that the two results of an exchange are equal.

## Quickstart

You need x86-64 Linux with AVX2, gcc, Python 3 and [Bazelisk](https://bazel.build/install/bazelisk), installed as
`bazel`. Rattle has no package manager and no binary release, so build its compiler from source first. That takes four
to six hours, needs [rustup](https://rustup.rs) and 32 GiB of memory, and has to be done once. Rattle's
[README](https://github.com/anthropics/rattle/blob/3237c1496bb7566637d2bacf51c67d8c984d4e56/rattle/README.md#building-from-source)
says more.

```bash
# Rattle, at the commit that this repository is proved with
git clone https://github.com/anthropics/rattle.git
git -C rattle checkout 3237c1496
(cd rattle/antt && rustup target add x86_64-unknown-linux-musl)
(cd rattle/rattle && ./bootstrap.sh)
```

Then get this repository beside it, check every proof, and run the tests:

```bash
git clone https://github.com/jiayaoqijia/x25519-dalek-rattle.git
cd x25519-dalek-rattle
bazel build //...
bazel run //example

# Write what the Rust crate does in each case, and compare that with the proved program
cargo run --release --manifest-path tests/oracle/Cargo.toml -- tests/vectors/all.txt
bazel run //tests/vector_test -- $PWD/tests/vectors/all.txt
```

The first build also checks the proofs of Rattle's standard library, which took about half an hour on 8 cores. This
library's own proofs took about a minute more, on a shared machine with 32 cores.

### In your own project

Add both modules to your `MODULE.bazel`, with the paths of your checkouts:

```starlark
bazel_dep(name = "rattle")
local_path_override(module_name = "rattle", path = "../rattle/rattle")

bazel_dep(name = "x25519_dalek_rattle")
local_path_override(module_name = "x25519_dalek_rattle", path = "../x25519-dalek-rattle")
```

and depend on the library in your `BUILD.bazel`:

```starlark
load("@rattle//bazel:rules.bzl", "rattle_binary")

rattle_binary(
    name = "app",
    deps = [
        "@rattle//library/std",
        "@x25519_dalek_rattle//x25519_dalek",
    ],
    o3 = True,
)
```

No function asks anything of its caller, so a program without contracts of its own needs no proofs.

## Formal verification

`bazel build` checks the proof of every contract, and makes no executable if one fails. These are parts of the
definition that the contracts rest on, from [`x25519_dalek/specs/Lib.antt`](x25519_dalek/specs/Lib.antt). Keys are lists
of 32 bytes, and numbers are whole numbers modulo p = 2^255 - 19:

```
ladder k x_1 =
    let s = passes k x_1 255 in
    let x_2 = cswap_first s.swap s.x_2 s.x_3 in
    let z_2 = cswap_first s.swap s.z_2 s.z_3 in
    mul x_2 (power z_2 (p - 2))

x25519 k u = encode_u_coordinate (ladder (decode_scalar k) (decode_u_coordinate u % p))

public_key secret = x25519 secret basepoint
```

One of the 255 passes is the body of the RFC's loop, line by line. **So the definition is the RFC's ladder, and not
"a multiple of a point".** That the ladder gives multiples is a theorem on top of it.

```mermaid
flowchart LR
    src["<b>x25519_dalek/src</b><br/>code with contracts"] --> rattle["<b>rattle</b><br/>the compiler"]
    specs["<b>x25519_dalek/specs</b><br/>what RFC 7748 says"] --> rattle
    rattle --> goals["proof goals"]
    goals --> antt{"<b>AnTT</b><br/>the proof checker"}
    proofs["<b>x25519_dalek/proofs</b><br/>answers to the goals"] --> antt
    antt -- "each goal is proved" --> exe["x86-64 executable"]
    antt -- "a goal is open" --> stop["no executable"]
    classDef good fill:#d3f9d8,stroke:#2b8a3e,color:#1b1b1b
    classDef bad fill:#ffe3e3,stroke:#c92a2a,color:#1b1b1b
    class exe good
    class stop bad
```

### What is proved

| Function | Promise |
|:--|:--|
| `x25519` | The 32 bytes of the RFC's function X25519 (section 5) |
| `PublicKey::from(&secret)`, for each kind of secret key | X25519 of the secret bytes and 9 (section 6.1) |
| `diffie_hellman`, for each kind of secret key | X25519 of the secret bytes and the other side's bytes |
| `was_contributory` | Whether some byte of the shared secret isn't 0 |
| `==` of public keys | Whether the two u-coordinates are the same number modulo p, as in the crate |
| `from`, `from_random_bytes`, `to_bytes`, `as_bytes`, `as_ref`, `clone` | The same 32 bytes |

The files in [`x25519_dalek/specs/Lemmas`](x25519_dalek/specs/Lemmas) have laws for callers:

| Lemma | Says |
|:--|:--|
| `Agreement.agreement` | `x25519 a (public_key b)` is `x25519 b (public_key a)`, for any two secret keys |
| `Agreement.commutes` | The same with another u-coordinate in place of 9, if it belongs to a point of the curve |
| `Agreement.public_key-is`, `Agreement.x25519-point` | The results are u-coordinates of multiples of a point |
| `Ladder.ladder-is` | The same for the ladder alone |
| `Bytes.decode_scalar-is` | A decoded scalar is a multiple of 8 from 2^254 up to 2^255 - 8 |
| `Bytes.not-contributory` | `was_contributory` is `false` just for 32 zero bytes |
| `Curve.join-associative` and others beside it | The points of the curve are a group |

About half of all u-coordinates belong to no point of the curve, but to its twist. For those the result is proved to be
the RFC's bytes too, but **no law says that it is a multiple of a point**. A public key that was made by this function
is never one of them.

[`example`](example) does a key exchange with an `assert!` that the two results are equal, and a proof that it never
fails.

### What the proofs rest on

> [!NOTE]
> Formal verification is never absolute. It moves the trust from the code to a smaller set of things.

- **The definition and the contracts.** A proof shows that the code does what they say, not that they say what you
  want. They are the part to review: [`x25519_dalek/specs/Lib.antt`](x25519_dalek/specs/Lib.antt)
  and the contracts in [`x25519_dalek/src`](x25519_dalek/src).
- **Rattle.** The proof is as good as AnTT's checker, the front end that reads the source, the contracts of the
  standard library, and the model of the processor and of Linux. Rattle's [threat model](https://github.com/anthropics/rattle/blob/3237c1496bb7566637d2bacf51c67d8c984d4e56/rattle/docs/THREAT_MODEL.md)
  lists these, with the holes that are known.
- **The whole program.** Rattle gives its guarantee to an executable, and the contracts of a library hold in one that
  it has verified. [`tests/vector_test`](tests/vector_test) is such a program.

The proofs say nothing about how hard it is to find a shared secret. [SOUNDNESS.md](SOUNDNESS.md) has the whole list.

### Secrets and time

The source has no branch and no place in memory that depends on a secret key or on a shared secret. The ladder always
makes 255 passes, and swaps with masks. `was_contributory` looks at all bytes before it answers.

**That doesn't make the program constant-time. No proof covers it, nobody has checked the machine code, and nothing has
been measured.** A compiler may turn a choice with masks into a branch. `std::hint::black_box` around the masks makes
that less likely, and no more than that. The Rust crate also wipes its secrets from memory when they are dropped, and
this library doesn't.

## What it took

| Lines, without comments and blank ones | |
|:--|--:|
| Code | 447 |
| Contracts | 82 |
| The definition | 87 |
| What the limbs of a number stand for | 11 |
| The RFC's examples | 125 |
| Proofs, with the laws for callers | 2,473 |

The contracts need only that the code does what the RFC's procedure does. That is mostly arithmetic with limbs. The
theorem that both sides agree took the rest: p is prime, the points of the curve are a group, and each pass of the
ladder goes from the points nP and (n + 1)P to the next two. The last part has to hold for every point, also where a
denominator is 0. The group and the field come from
[ed25519-dalek-rattle](https://github.com/jiayaoqijia/ed25519-dalek-rattle), and the ladder is new.

## Design

```mermaid
flowchart TB
    keys["secret keys, public keys, shared secrets<br/><code>keys.rt</code>"]
    ladder["decoding, the Montgomery ladder<br/><code>ladder.rt</code>"]
    field["numbers modulo 2^255 - 19<br/><code>field.rt</code>, limbs of 51 bits"]
    bytes["32 bytes as four words<br/><code>bytes.rt</code>"]
    keys --> ladder
    ladder --> field
    ladder --> bytes
    classDef part fill:#d0ebff,stroke:#1971c2,color:#1b1b1b
    class keys,ladder,field,bytes part
```

- **The ladder** is the RFC's pseudocode with the same names. It works on two points at once and needs only their
  u-coordinates, as fractions x/z.
- **A number** has five limbs of 51 bits. A sum has no carries, and the next product takes care of them.
- **The inverse** at the end is the power p - 2, with 254 squarings and 11 products.
- **Public keys** take the same way as shared secrets, with 9 as the u-coordinate. The Rust crate has a faster one, with
  tables on the Edwards form of the curve. See [the benchmarks](#benchmarks).

The interface is that of the Rust crate, and the code is new.

## API

`x25519` is the function on bytes, and `X25519_BASEPOINT_BYTES` are the bytes of the number 9. `PublicKey` and
`StaticSecret` come from 32 bytes with `from`, and have `to_bytes`, `as_bytes` and `as_ref`. `EphemeralSecret`,
`ReusableSecret` and `StaticSecret` have `diffie_hellman`, and `PublicKey::from` takes a reference to any of them.
`SharedSecret` has `to_bytes`, `as_bytes`, `as_ref` and `was_contributory`. Public keys and the last two kinds of secret
keys can be cloned.

Three things that this library does as the Rust crate does, and that can surprise:

- `diffie_hellman` takes every public key. With one of small order the shared secret is 32 zero bytes, whatever the
  secret key is. Ask `was_contributory` if your protocol has to refuse that.
- Two public keys can be equal with `==` and have other bytes, because the highest bit doesn't count and numbers from p
  on are reduced.
- A secret key keeps the bytes that it was made from. The bits that the RFC fixes are fixed at each use.

Two things differ. `EphemeralSecret::from_random_bytes` and `ReusableSecret::from_random_bytes` take 32 bytes in place
of the crate's `random_from_rng`, so the caller has to bring good ones. And all types are always there, while the crate
has features for two of them.

### What is missing

- **Random numbers**: `random`, `random_from_rng`. Bring 32 bytes from the operating system's generator for secrets.
- **Wiping** secrets when they are dropped (`Zeroize`).
- **`Debug` and `Hash`** for public keys, and **Serde**.
- **The tables** that make public keys faster in the crate.
- A `no_std` build, and other systems than x86-64 Linux.

## Use it with an AI model

[`skills/x25519-dalek-rattle`](skills/x25519-dalek-rattle/SKILL.md) is a skill for Claude Code and other tools that
read [Agent Skills](https://agentskills.io). It tells the model how to add the library to a project, what each function
promises, and how to use that in a proof. It also tells it to keep real keys away. In Claude Code:

```
/plugin marketplace add jiayaoqijia/x25519-dalek-rattle
/plugin install x25519-dalek-rattle@x25519-dalek-rattle
```

Or copy the folder into your tool's folder of skills:

```bash
cp -r skills/x25519-dalek-rattle ~/.claude/skills/
```

Then ask for what you need, for example:

> Write a program with two sides that exchange X25519 keys, and prove that both end with the same secret.

Rattle's own [two skills](https://github.com/anthropics/rattle/tree/3237c1496bb7566637d2bacf51c67d8c984d4e56/skills)
help with the language and its proofs, so install them too.

## Layout

| Folder | Contents |
|:--|:--|
| [`x25519_dalek/src`](x25519_dalek/src) | The code with its contracts |
| [`x25519_dalek/specs`](x25519_dalek/specs) | The definition, the RFC's examples, and laws for callers |
| [`x25519_dalek/proofs`](x25519_dalek/proofs) | The proofs |
| [`example`](example) | A small program with a contract and its proof, to start from |
| [`skills`](skills) | The [skill for AI models](#use-it-with-an-ai-model) |
| [`tests/oracle`](tests/oracle) | A Rust program that writes what the Rust crate does in each case |
| [`tests/vector_test`](tests/vector_test) | The proved program that compares its own results with that |
| [`bench`](bench) | The benchmarks, here and in Rust |

## Tests

The proved program does the same as the Rust crate 3.0.0 in all of 80,957 cases:

- the test vectors of RFC 7748: section 5.2 with its 1 and 1,000 iterations, and section 6.1
- all 518 X25519 tests of [Wycheproof](https://github.com/C2SP/wycheproof)
- 168 odd u-coordinates with four scalars each: 0 to 40, p - 20 to p + 18, and those of order 8, with the highest bit
  clear and set. Each of them is also compared with each other one by `==`
- scalars and u-coordinates with one bit set or one bit clear, for all 256 bits
- 10,000 random triples of two secret keys and a u-coordinate, with both sides of the exchange, and `==` of public keys
  that differ in one bit

89 of the shared secrets are zero. Cases for `x25519` and for public keys go through all three kinds of secret keys.
With the word `million` as its second argument, the Rust program adds the RFC's test with 1,000,000 iterations, and that
passes too. It takes about a minute on each side. The [quickstart](#quickstart) has the commands.

<details>
<summary><b>Forty-two planted bugs, and the build refused each of them</b></summary>

A contract can be proved and still say too little. As a check on that, these bugs were planted one at a time:

**The field**

- a difference adds a number that isn't twice p
- a sum takes one limb twice from the same number
- a product counts 2^255 as 18 and not 19, in one place
- a square takes one of its products once and not twice
- the last carry comes back 18 times and not 19 times
- the choice between two numbers takes one wrong limb
- one limb is shifted by one bit too few when a number is read
- the highest bit of a u-coordinate is kept
- the number p isn't reduced to 0
- a carry is read at bit 50 and not 51
- the power for the inverse has one squaring less
- the constant of the ladder is 121666
- comparing two numbers looks at one word twice

**Bytes**

- two bytes are swapped when a number is written
- the third word is read twice
- the test for zero leaves out the last word

**The ladder**

- only two of the three low bits of the scalar are cleared
- bit 255 of the scalar is kept
- bit 253 of the scalar is set, and not bit 254
- a bit is read from the wrong word
- a bit's place in its word is taken modulo 32 and not 64
- the swap is an "or", and not an "exclusive or"
- z_3 is swapped the wrong way
- x_2 is AA * AA
- z_2 takes BB in place of AA
- z_3 lacks its factor x_1
- the loop has one pass less
- z_3 starts as 0
- the last swap leaves z as it is
- `x25519` takes the scalar and the u-coordinate the other way round

**Keys**

- the base point is 8
- `was_contributory` lacks its "not"
- `diffie_hellman` of an `EphemeralSecret` takes the two keys the other way round
- the same for a `StaticSecret`
- `diffie_hellman` of a `ReusableSecret` takes the secret bytes as the public key
- the public key of an `EphemeralSecret` is computed from another u-coordinate than 9
- the same for a `ReusableSecret`
- the same for a `StaticSecret`
- `==` of public keys multiplies one of them by 121665
- a `StaticSecret` forgets its bytes

**The definition**

- its constant is 121666, and then it no longer gives the RFC's examples
- one byte of an example is another one

Some proofs name the steps of the code, so a build also refuses a harmless change that gives a step another name. No
bug above was refused for that: each log shows a value that differs, an equation that no longer follows, or a goal of
the contract that stays open.

**Two changes that the build accepts.** One removes `black_box` from the mask of the swap, and the other one makes the
swap branch on the secret bit. Both give the same results, so no test here finds them either. That is what it means that
nothing here says anything about time.

</details>

## Benchmarks

The time for one call, with 64 random keys, and the lower the better. `Rust` is `x25519-dalek` 3.0.0, compiled by rustc
1.97 with LTO. Rattle always assumes a processor of the level x86-64-v3, which has AVX2. The last two columns let rustc
assume AVX2, or all of that level.

| | This crate | Rust | Rust with AVX2 | Rust for x86-64-v3 |
|:--|--:|--:|--:|--:|
| `x25519` | **60.38 µs** | 68.36 µs | 66.46 µs | 60.41 µs |
| `diffie_hellman` | **60.13 µs** | 68.05 µs | 66.85 µs | 60.44 µs |
| Public key of a secret key | 60.16 µs | 22.03 µs | 20.52 µs | **19.50 µs** |

**This library is slower at public keys**, by a factor of 2.7 to 3.1. The Rust crate computes them with tables on the
Edwards form of the curve, and this library uses the ladder for them too. A shared secret takes 12 % less time than with
the crate as it is usually compiled. If rustc may use everything that Rattle assumes of a processor (x86-64-v3, which has
more than AVX2), then there is no difference that counts.

These are the best of 5 rounds of 301 runs each on a shared cloud machine (Intel Xeon at 2.2 GHz), with other work going
on beside them. `bazel run //bench` and `cargo run --release` in `bench/rust` time the same source.

## FAQ

### Is it ready for production?

No. Don't give it a secret key that protects anything. It isn't known to be constant-time, Rattle is a research preview,
and this code has had no security audit and has no users yet.

### May I use the shared secret as a key?

Protocols put it through a hash first, often together with both public keys. RFC 7748 says more in its section 6.1. This
library gives the 32 bytes and no more.

### Why does a public key of small order give no error?

Because the RFC and the crate give none. Some protocols need the check, and others don't. `was_contributory` makes it.

### Can I use it from Rust or C?

No. Rattle looks like Rust, but it's a language of its own, and there is no C interface. Use `x25519-dalek` there.

### Do I have to read the proofs?

No. Each build checks them, and refuses a proof with a hole or with an axiom that the build file doesn't list. None
is listed here. Read the definition in `x25519_dalek/specs/Lib.antt` and the contracts in `x25519_dalek/src`.

### What happens if I change the code?

The build fails until the proofs fit again. `bazel run //x25519_dalek:x25519_dalek.dev` is faster than a build and
lists the goals that are open, but it gives no verdict.

### Why is there no CI badge?

There is no CI. Checking the proofs needs a large machine, so each version is built and tested on a Linux machine
before it is pushed.

## Security

Nobody has audited this code. If you think that you have found a security bug, please report it
[privately](https://github.com/jiayaoqijia/x25519-dalek-rattle/security/advisories/new), and not in a public issue.
[SECURITY.md](SECURITY.md) says what counts as one. A contract that is proved but says the wrong thing does.

## Contributing

Issues and pull requests are welcome. [CONTRIBUTING.md](CONTRIBUTING.md) says what a change needs.

## License and credits

x25519-dalek-rattle is free software under the [GNU General Public License, version 3](LICENSE). You may use, study,
change and share it. If you distribute a program that contains it, that program has to be under a compatible license,
with its source.

The interface is that of
[`x25519-dalek`](https://github.com/dalek-cryptography/curve25519-dalek/tree/main/x25519-dalek), by isis agora
lovecruft, DebugSteven and others, which is under the BSD 3-Clause license. They have no part in this port, and don't
endorse it. [THIRD_PARTY.md](THIRD_PARTY.md) says what comes from where.

The layout of this page follows [mlkem-native](https://github.com/pq-code-package/mlkem-native) and
[ETH2030](https://github.com/alt-research/eth2030).
