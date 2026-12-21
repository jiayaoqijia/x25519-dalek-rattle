# Security

**Don't use this with real keys, and not in production.** Nothing here is known to run in constant time, nobody has
audited it, and it is a research project. Only the newest commit on `main` gets fixes.

## Report a bug

Please report security bugs [privately on
GitHub](https://github.com/jiayaoqijia/x25519-dalek-rattle/security/advisories/new), and not in a public issue. Say
which commit you used, and give the input or the code that shows the bug. Never send a secret key that is in use.

These count as security bugs:

- Undefined behaviour in a program that Rattle has verified, such as a read outside an array.
- A result that breaks a function's contract, or that differs from the Rust crate's.
- A contract that is proved but says the wrong thing or too little, or a proof that rests on an axiom.
- A definition that doesn't say what RFC 7748 says.
- A branch or a place in memory in the source that depends on a secret key or a shared secret.

These are known, so they need no report:

- The proofs say nothing about time, so the machine code may leak a secret key by its timing.
- Secret keys and shared secrets aren't wiped from memory.
- `diffie_hellman` takes public keys of small order and gives 32 zero bytes for them, as the RFC and the Rust crate do.
  `was_contributory` tells.
- Public keys whose number isn't below p are taken, as the RFC asks.
- A program can end because it has no stack or heap left.

No advisory is known for the Rust crate `x25519-dalek` itself. There are two for `curve25519-dalek`, which it is built
on. [RUSTSEC-2026-0620](https://rustsec.org/advisories/RUSTSEC-2026-0620.html) is about wrong multiples of some points
with AVX-512, and the proofs here cover that kind of bug.
[RUSTSEC-2024-0344](https://rustsec.org/advisories/RUSTSEC-2024-0344.html) is about timing, and nothing here rules that
out.

Bugs in the compiler, the proof checker or the standard library belong to
[Rattle](https://github.com/anthropics/rattle).
