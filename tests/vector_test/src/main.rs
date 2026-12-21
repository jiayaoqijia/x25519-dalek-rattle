// Copyright 2026 The x25519-dalek-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

// Reads the file named on the command line, which tests/oracle wrote, and does each case again with this library.
// The first lines of tests/oracle/src/main.rs say what a line holds.

use x25519_dalek::{
    EphemeralSecret, PublicKey, ReusableSecret, SharedSecret, StaticSecret, X25519_BASEPOINT_BYTES, x25519,
};

fn value(digit: u8) -> u8 {
    if digit <= b'9' { digit - b'0' } else { digit - b'a' + 10 }
}

fn unhex(text: &str) -> [u8; 32] {
    let digits = text.as_bytes();
    let mut bytes = [0; 32];
    for i in 0..32 {
        bytes[i] = value(digits[2 * i]) << 4 | value(digits[2 * i + 1]);
    }
    bytes
}

fn hex(bytes: &[u8]) -> String {
    let mut text = String::new();
    for byte in bytes {
        text.push(char::from(b"0123456789abcdef"[(*byte >> 4) as usize]));
        text.push(char::from(b"0123456789abcdef"[(*byte & 15) as usize]));
    }
    text
}

fn same(shared: &SharedSecret, bytes: &[u8; 32]) -> bool {
    let all: &[u8] = shared.as_ref();
    shared.to_bytes() == *bytes && shared.as_bytes() == bytes && all == &bytes[..]
}

// All three kinds of secret keys have to give what the function gives.
fn function(k: [u8; 32], u: [u8; 32]) -> String {
    let result = x25519(k, u);
    let public = PublicKey::from(u);
    let (once, again) = (EphemeralSecret::from_random_bytes(k), ReusableSecret::from_random_bytes(k));
    let secret = StaticSecret::from(k);
    let shared = secret.diffie_hellman(&public);
    if !same(&shared, &result)
        || !same(&once.diffie_hellman(&public), &result)
        || !same(&again.clone().diffie_hellman(&public), &result)
        || !same(&again.diffie_hellman(&public), &result)
    {
        return "the kinds of secret keys differ".to_string();
    }
    if secret.to_bytes() != k || secret.as_bytes() != &k || public.to_bytes() != u || public.as_bytes() != &u {
        return "the bytes of a key changed".to_string();
    }
    format!("{} {}", hex(&result), shared.was_contributory())
}

fn key(k: [u8; 32]) -> String {
    let public = PublicKey::from(&StaticSecret::from(k)).to_bytes();
    let once = PublicKey::from(&EphemeralSecret::from_random_bytes(k)).to_bytes();
    let again = PublicKey::from(&ReusableSecret::from_random_bytes(k)).to_bytes();
    if public != once || public != again || public != x25519(k, X25519_BASEPOINT_BYTES) {
        return "the kinds of secret keys differ".to_string();
    }
    hex(&public)
}

fn agree(a: [u8; 32], b: [u8; 32]) -> String {
    let (a, b) = (StaticSecret::from(a), StaticSecret::from(b));
    let one = a.diffie_hellman(&PublicKey::from(&b)).to_bytes();
    let other = b.diffie_hellman(&PublicKey::from(&a)).to_bytes();
    if one != other {
        return "the two sides differ".to_string();
    }
    hex(&one)
}

fn iterate(count: usize) -> String {
    let mut k = X25519_BASEPOINT_BYTES;
    let mut u = X25519_BASEPOINT_BYTES;
    for _ in 0..count {
        let next = x25519(k, u);
        u = k;
        k = next;
    }
    hex(&k)
}

fn answer(words: &[&str]) -> String {
    match words[0] {
        "X" => function(unhex(words[1]), unhex(words[2])),
        "K" => key(unhex(words[1])),
        "A" => agree(unhex(words[1]), unhex(words[2])),
        "E" => format!("{}", PublicKey::from(unhex(words[1])) == PublicKey::from(unhex(words[2]))),
        "I" => match words[1].parse::<usize>() {
            Ok(count) => iterate(count),
            Err(_) => "no number".to_string(),
        },
        _ => "what is this?".to_string(),
    }
}

// How many words of a line are the question.
fn asked(kind: &str) -> usize {
    match kind {
        "K" | "I" => 2,
        _ => 3,
    }
}

fn main() {
    let path = match std::env::args().nth(1) {
        Some(path) => path,
        None => {
            println!("name the file that tests/oracle wrote");
            std::process::exit(2);
        }
    };
    let data = match std::fs::read_to_string(&path) {
        Ok(data) => data,
        Err(error) => {
            println!("can't read {}: {}", path, error);
            std::process::exit(2);
        }
    };
    let (mut passed, mut failed) = (0, 0);
    for line in data.lines() {
        let words: Vec<&str> = line.split(' ').collect();
        let count = asked(words[0]);
        let expected = words[count..].join(" ");
        let found = answer(&words[..count]);
        if found == expected {
            passed += 1;
        } else {
            failed += 1;
            if failed <= 20 {
                println!("{}\n  here:  {}\n  there: {}", words[..count].join(" "), found, expected);
            }
        }
    }
    println!("{} passed, {} failed", passed, failed);
    if failed > 0 || passed == 0 {
        std::process::exit(1);
    }
}
