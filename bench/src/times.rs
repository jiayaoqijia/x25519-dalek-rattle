// Copyright 2026 The x25519-dalek-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

// Times each function on 64 random keys, one after the other. This file also compiles against the Rust crate
// `x25519-dalek`, with which it compares: see README.md.

use std::hint::black_box;
use std::time::Instant;
use x25519_dalek::{PublicKey, StaticSecret, x25519};

const COUNT: usize = 64;
const RUNS: usize = 301;

struct Random {
    state: u64,
}

impl Random {
    fn next(&mut self) -> u64 {
        self.state = self.state.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        self.state ^ self.state >> 32
    }

    fn bytes(&mut self) -> [u8; 32] {
        let mut bytes = [0; 32];
        for byte in bytes.iter_mut() {
            *byte = self.next() as u8;
        }
        bytes
    }
}

// The least time of all runs, for one call.
fn report<F: FnMut()>(name: &str, mut all: F) {
    let mut best = u64::MAX;
    for _ in 0..RUNS {
        let start = Instant::now();
        all();
        best = best.min(start.elapsed().as_nanos() as u64);
    }
    let nanos = best / COUNT as u64;
    println!("{:<34} {:>4}.{:02} us", name, nanos / 1000, nanos % 1000 / 10);
}

pub fn all() {
    let mut random = Random { state: 20261221 };
    let mut scalars: Vec<[u8; 32]> = Vec::new();
    let mut coordinates: Vec<[u8; 32]> = Vec::new();
    let mut secrets: Vec<StaticSecret> = Vec::new();
    let mut publics: Vec<PublicKey> = Vec::new();
    for _ in 0..COUNT {
        let bytes = random.bytes();
        scalars.push(bytes);
        coordinates.push(random.bytes());
        secrets.push(StaticSecret::from(bytes));
        publics.push(PublicKey::from(&StaticSecret::from(random.bytes())));
    }

    report("x25519", || {
        for i in 0..COUNT {
            black_box(x25519(black_box(&scalars)[i], black_box(&coordinates)[i]));
        }
    });
    report("diffie_hellman", || {
        for i in 0..COUNT {
            black_box(black_box(&secrets)[i].diffie_hellman(&black_box(&publics)[i]).to_bytes());
        }
    });
    report("public key of a secret key", || {
        for secret in black_box(&secrets).iter() {
            black_box(PublicKey::from(secret));
        }
    });
}
