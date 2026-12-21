// Copyright 2026 The x25519-dalek-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

//! Writes what the Rust crate `x25519-dalek` 3.0.0 does with many inputs, for the vector test.
//!
//! It takes the path of the file, and creates the folder if need be. With the word `million` after it, there is a case
//! more, which takes a minute. Each line is one case, and its words are separated by spaces. Bytes are in hex:
//!
//! - `X k u result contributory`: the function `x25519`, and `was_contributory` of the shared secret.
//! - `K k public`: the public key of a secret key.
//! - `A a b shared`: the shared secret of two secret keys, which is the same for both sides.
//! - `E one other equal`: `==` of two public keys.
//! - `I count result`: the second test of RFC 7748, section 5.2, after so many iterations.
//!
//! It checks on the way that the crate gives the answers of the RFC and of Wycheproof.

use std::fmt::Write;
use std::path::Path;
use wycheproof::xdh;
use x25519_dalek::{x25519, PublicKey, StaticSecret, X25519_BASEPOINT_BYTES};

/// Numbers that are the same in every run (splitmix64).
struct Numbers(u64);

impl Numbers {
    fn next(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9e37_79b9_7f4a_7c15);
        let mut z = self.0;
        z = (z ^ z >> 30).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        z = (z ^ z >> 27).wrapping_mul(0x94d0_49bb_1331_11eb);
        z ^ z >> 31
    }

    fn below(&mut self, n: usize) -> usize {
        (self.next() % n as u64) as usize
    }

    fn bytes(&mut self) -> [u8; 32] {
        std::array::from_fn(|_| self.next() as u8)
    }
}

fn hex(bytes: &[u8]) -> String {
    bytes.iter().fold(String::new(), |mut text, byte| {
        write!(text, "{byte:02x}").unwrap();
        text
    })
}

fn unhex(text: &str) -> [u8; 32] {
    assert_eq!(text.len(), 64);
    std::array::from_fn(|i| u8::from_str_radix(&text[2 * i..2 * i + 2], 16).unwrap())
}

#[derive(Default)]
struct Cases {
    text: String,
    count: usize,
    zero: usize,
}

impl Cases {
    fn add(&mut self, line: String) {
        self.text.push_str(&line);
        self.text.push('\n');
        self.count += 1;
    }

    fn function(&mut self, k: [u8; 32], u: [u8; 32]) -> [u8; 32] {
        let result = x25519(k, u);
        let shared = StaticSecret::from(k).diffie_hellman(&PublicKey::from(u));
        assert_eq!(shared.to_bytes(), result);
        assert_eq!(shared.was_contributory(), result != [0; 32]);
        self.zero += !shared.was_contributory() as usize;
        self.add(format!("X {} {} {} {}", hex(&k), hex(&u), hex(&result), shared.was_contributory()));
        result
    }

    fn key(&mut self, k: [u8; 32]) -> [u8; 32] {
        let public = PublicKey::from(&StaticSecret::from(k)).to_bytes();
        assert_eq!(public, x25519(k, X25519_BASEPOINT_BYTES));
        self.add(format!("K {} {}", hex(&k), hex(&public)));
        public
    }

    fn agree(&mut self, a: [u8; 32], b: [u8; 32]) -> [u8; 32] {
        let shared = x25519(a, x25519(b, X25519_BASEPOINT_BYTES));
        assert_eq!(shared, x25519(b, x25519(a, X25519_BASEPOINT_BYTES)));
        self.add(format!("A {} {} {}", hex(&a), hex(&b), hex(&shared)));
        shared
    }

    fn equal(&mut self, one: [u8; 32], other: [u8; 32]) -> bool {
        let equal = PublicKey::from(one) == PublicKey::from(other);
        self.add(format!("E {} {} {equal}", hex(&one), hex(&other)));
        equal
    }

    fn iterate(&mut self, count: usize) -> [u8; 32] {
        let (mut k, mut u) = (X25519_BASEPOINT_BYTES, X25519_BASEPOINT_BYTES);
        for _ in 0..count {
            (k, u) = (x25519(k, u), k);
        }
        self.add(format!("I {count} {}", hex(&k)));
        k
    }
}

/// The numbers from 0 to 40, from p - 20 to p + 18 and just below 2^255, which overlap, and the two u-coordinates of
/// order 8. All of them come with the highest bit clear and set.
fn odd_coordinates() -> Vec<[u8; 32]> {
    let mut all = Vec::new();
    for low in 0..=40u8 {
        let mut small = [0; 32];
        small[0] = low;
        // p is 2^255 - 19, so its lowest byte is 0xed.
        let mut around = [255; 32];
        around[31] = 127;
        around[0] = 0xd9 + low.min(38);
        all.push(small);
        all.push(around);
    }
    all.push(unhex("e0eb7a7c3b41b8ae1656e3faf19fc46ada098deb9c32b1fd866205165f49b800"));
    all.push(unhex("5f9c95bca3508c24b1d0b1559c83ef5b04445cc4581c8e86d8224eddd09f1157"));
    for i in 0..all.len() {
        let mut bytes = all[i];
        bytes[31] |= 128;
        all.push(bytes);
    }
    all
}

fn main() {
    let path = std::env::args().nth(1).expect("name the file to write");
    let million = std::env::args().nth(2).is_some_and(|word| word == "million");
    let mut cases = Cases::default();
    let mut numbers = Numbers(7748);

    // RFC 7748, section 5.2
    for [k, u, result] in [
        [
            "a546e36bf0527c9d3b16154b82465edd62144c0ac1fc5a18506a2244ba449ac4",
            "e6db6867583030db3594c1a424b15f7c726624ec26b3353b10a903a6d0ab1c4c",
            "c3da55379de9c6908e94ea4df28d084f32eccf03491c71f754b4075577a28552",
        ],
        [
            "4b66e9d4d1b4673c5ad22691957d6af5c11b6421e0ea01d42ca4169e7918ba0d",
            "e5210f12786811d3f4b7959d0538ae2c31dbe7106fc03c3efc4cd549c715a493",
            "95cbde9476e8907d7aade45cb4b873f88b595a68799fa152e6f8f7647aac7957",
        ],
    ] {
        assert_eq!(cases.function(unhex(k), unhex(u)), unhex(result));
    }
    assert_eq!(cases.iterate(1), unhex("422c8e7a6227d7bca1350b3e2bb7279f7897b87bb6854b783c60e80311ae3079"));
    assert_eq!(cases.iterate(1000), unhex("684cf59ba83309552800ef566f2f4d3c1c3887c49360e3875f2eb94d99532c51"));
    if million {
        assert_eq!(cases.iterate(1_000_000), unhex("7c3911e0ab2586fd864497297e575e6f3bc601c0883c30df5f4dd2d24f665424"));
    }

    // Section 6.1
    let alice = unhex("77076d0a7318a57d3c16c17251b26645df4c2f87ebc0992ab177fba51db92c2a");
    let bob = unhex("5dab087e624a8a4b79e17f8b83800ee66f3bb1292618b6fd1c2f8b27ff88e0eb");
    assert_eq!(cases.key(alice), unhex("8520f0098930a754748b7ddcb43ef75a0dbf3a0d26381af4eba4a98eaa9b4e6a"));
    assert_eq!(cases.key(bob), unhex("de9edb7d7b7dc1b4d35b61c2ece435373f8343c85b78674dadfc7e146f882b4f"));
    assert_eq!(cases.agree(alice, bob), unhex("4a5d9d5ba4ce2de1728e3bf480350f25e07e21c947d19e3376f09b3c1e161742"));
    let of_rfc = cases.count;

    for group in xdh::TestSet::load(xdh::TestName::X25519).unwrap().test_groups {
        for test in group.tests {
            let k = test.private_key.as_ref().try_into().unwrap();
            let u = test.public_key.as_ref().try_into().unwrap();
            assert_eq!(cases.function(k, u)[..], test.shared_secret[..], "Wycheproof {}", test.tc_id);
        }
    }
    let of_wycheproof = cases.count - of_rfc;

    // Odd u-coordinates with some scalars, and odd scalars with some u-coordinates
    let odd = odd_coordinates();
    for u in &odd {
        for k in [[0; 32], [255; 32], numbers.bytes(), numbers.bytes()] {
            cases.function(k, *u);
        }
        for other in &odd {
            cases.equal(*u, *other);
        }
    }
    let of_odd = cases.count - of_rfc - of_wycheproof;
    for bit in 0..256 {
        let mut k = [0; 32];
        k[bit / 8] = 1 << (bit % 8);
        let others = k.map(|byte| !byte);
        for k in [k, others] {
            cases.key(k);
            cases.function(k, numbers.bytes());
        }
        // The same bits in u
        cases.function(numbers.bytes(), k);
        cases.function(numbers.bytes(), others);
    }

    // About half of all numbers are u-coordinates of the curve, and the others are of its twist.
    for _ in 0..10_000 {
        let (a, b, u) = (numbers.bytes(), numbers.bytes(), numbers.bytes());
        cases.function(a, u);
        cases.key(a);
        cases.agree(a, b);
        assert!(cases.equal(u, u));
        let mut other = u;
        other[numbers.below(32)] ^= 1 << numbers.below(8);
        cases.equal(u, other);
    }

    if let Some(folder) = Path::new(&path).parent() {
        std::fs::create_dir_all(folder).unwrap();
    }
    std::fs::write(&path, &cases.text).unwrap();
    println!(
        "{} cases, with {of_rfc} from RFC 7748, {of_wycheproof} from Wycheproof, and {of_odd} with odd u-coordinates; \
         {} shared secrets are zero",
        cases.count, cases.zero
    );
}
