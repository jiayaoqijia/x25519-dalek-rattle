---
name: x25519-dalek-rattle
description: "Use x25519-dalek-rattle, the proved X25519 key exchange for Rattle. Use when Rattle code (.rt files) has to derive X25519 public keys or shared secrets, when porting Rust code that uses the `x25519-dalek` crate, or when a proof has to say what a key exchange gives or that both sides agree. For research only: never with real secret keys."
license: GPL-3.0-only
---

# x25519-dalek-rattle

X25519 as RFC 7748 defines it, with the interface of the Rust crate `x25519-dalek` 3.0.0. Every function has an exact
contract, so your own proofs can build on them.

## Never with real keys

**Don't give this library a secret key that protects anything, and don't help to do so.** Tell the user why:

- Nothing here is known to be constant-time. The source has no branch that depends on a secret, but the compiler can add
  one, no proof covers time, and nobody has checked the machine code.
- Secret keys and shared secrets aren't wiped from memory after use.
- Nobody has audited the code, and Rattle is a research preview.

Use the keys of RFC 7748, section 6.1, for tests and examples. Don't read, print or store a user's own key. If somebody
needs a key exchange in production, point them to `x25519-dalek` itself or to another audited library.

## Set up

Rattle builds on x86-64 Linux only, and this library needs a processor with AVX2. On another system, work in a Linux
machine that has a built checkout of [Rattle](https://github.com/anthropics/rattle). This library is proved with
Rattle's commit `3237c1496`.

1. Look for a checkout of `x25519-dalek-rattle`. If there is none, clone
   `https://github.com/jiayaoqijia/x25519-dalek-rattle.git` beside the project.
2. Add this to the project's `MODULE.bazel`, with the real paths. Every module has to use the same `rattle`.

   ```starlark
   bazel_dep(name = "rattle")
   local_path_override(module_name = "rattle", path = "../rattle/rattle")

   bazel_dep(name = "x25519_dalek_rattle")
   local_path_override(module_name = "x25519_dalek_rattle", path = "../x25519-dalek-rattle")
   ```

3. Add `"@x25519_dalek_rattle//x25519_dalek"` to the `deps` of the target in `BUILD.bazel`, beside
   `"@rattle//library/std"`. Set `o3 = True` on the binary, as the benchmarks do.

[`example`](../../example) is a whole program with a contract and its proof. Copy from it, since every build of the
library checks it.

## Call it

```rattle
use x25519_dalek::{PublicKey, StaticSecret};

// `secret` is a `[u8; 32]`, and `theirs` the 32 bytes that the other side sent.
let secret = StaticSecret::from(secret);
let public: [u8; 32] = PublicKey::from(&secret).to_bytes();
let shared = secret.diffie_hellman(&PublicKey::from(theirs));
if shared.was_contributory() {
    let bytes: [u8; 32] = shared.to_bytes();
}
```

- **There is no random generator.** `EphemeralSecret::from_random_bytes` and `ReusableSecret::from_random_bytes` take 32
  bytes in place of the crate's `random_from_rng` and `random`. `StaticSecret` has `From<[u8; 32]>`.
- **Three kinds of secret keys**: `EphemeralSecret` is used up by `diffie_hellman`, `ReusableSecret` isn't, and only
  `StaticSecret` gives its bytes back.
- **`was_contributory` is `false`** if the shared secret is 32 zero bytes, as with a public key of small order. Many
  protocols have to refuse that.
- **A shared secret isn't a key yet.** Protocols hash it, often with both public keys. That is up to the caller.
- **Two public keys can be equal with `==` and have other bytes**: u and u + p, or the highest bit. Compare
  `to_bytes()` if the bytes matter.
- **Not there**: wiping, `Debug`, `Hash`, Serde.

## Prove with it

In a contract, a secret key, a `PublicKey` and a `SharedSecret` are the lists of their 32 bytes.
`Rattle.x25519_dalek.specs` has the definitions:

| Word | Meaning |
|:--|:--|
| `x25519 k u` | The 32 bytes of the RFC's function |
| `public_key secret` | `x25519 secret basepoint` |
| `was_contributory shared` | What the method promises: `true` or `false` |
| `same_key a b` | What `==` of two public keys promises |
| `decode_scalar k`, `decode_u_coordinate u` | The two numbers |

After `let shared = secret.diffie_hellman(&public)`, the fact is `known.diffie_hellman.ensures.value`, which says that
`shared` is `x25519` of the two lists. No function has a `requires`.

`Rattle.x25519_dalek.specs.Lemmas` has the laws that callers need:

| Lemma | Says |
|:--|:--|
| `Agreement.agreement a b` | `x25519 a (public_key b) ≡ x25519 b (public_key a)`, for lists of 32 bytes |
| `Agreement.commutes a b u P` | The same with a third number in place of 9, if it belongs to a point of the curve |
| `Agreement.x25519-point k u P` | The result is the u-coordinate of a multiple of P |
| `Bytes.not-contributory shared` | `was_contributory` is `false` just for 32 zero bytes |

`agreement` asks for the lengths and for bytes below 256. In a proof these are `known.ranges.NAME-length` and
`known.ranges.NAME-items`, as the example shows.

Don't let the proof checker unfold `x25519` or `ladder` for unknown bytes. Use the lemmas, and give `cc` or `grind only`
just the facts that it needs.

## Check your work

- `bazel run //PACKAGE:NAME.dev` lists open goals in seconds to minutes, but gives no verdict. Only `bazel build` with
  exit status 0 does.
- The first build also checks Rattle's standard library, which takes about half an hour on 8 cores.
- If a goal stays open, strengthen an invariant or add a lemma. Don't weaken a contract, and don't use `unproved`,
  `proved = False` or an axiom, because then the proof says nothing.
- Rattle's own `rattle` and `antt` skills explain contracts, invariants and tactics.

## License

The library is under GPL-3.0. Tell the user if their project isn't under a compatible license, because a program that
contains the library can then not be distributed.
