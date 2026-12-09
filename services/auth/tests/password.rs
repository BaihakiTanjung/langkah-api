//! Password hashing and token plumbing, asserted directly: these are the two
//! places where a quiet regression would be a security bug rather than a bug.

use auth::password::{hash_password, random_token, token_hash, verify_password};

#[test]
fn hash_verifies_and_rejects_the_wrong_password() {
    let hash = hash_password("rahasia-sekali").expect("hash");
    assert!(
        hash.starts_with("$argon2id$"),
        "unexpected PHC string: {hash}"
    );

    assert_eq!(verify_password("rahasia-sekali", &hash), (true, false));
    assert_eq!(verify_password("salah", &hash), (false, false));

    // A malformed stored value is a failed login, never a panic.
    assert_eq!(verify_password("x", "not-a-phc-string"), (false, false));
}

#[test]
fn every_hash_is_salted() {
    let a = hash_password("same-password").unwrap();
    let b = hash_password("same-password").unwrap();
    assert_ne!(a, b, "identical hashes mean the salt is not random");
}

#[test]
fn old_parameters_are_flagged_for_rehash() {
    use argon2::{password_hash::PasswordHasher, Argon2, Params};
    // t=1 is weaker than the current default (t=2): exactly the case
    // rehash-on-login exists for.
    let weak = Argon2::new(
        argon2::Algorithm::Argon2id,
        argon2::Version::V0x13,
        Params::new(19 * 1024, 1, 1, None).unwrap(),
    )
    .hash_password(b"rahasia-sekali")
    .unwrap()
    .to_string();

    assert_eq!(verify_password("rahasia-sekali", &weak), (true, true));
}

#[test]
fn token_hash_is_stable_and_not_the_token() {
    let token = random_token();
    assert_eq!(token_hash(&token), token_hash(&token));
    assert_ne!(token_hash(&token).as_slice(), token.as_bytes());
    assert_ne!(random_token(), token);
    // 32 bytes of entropy in base64url = 43 chars, no padding.
    assert_eq!(token.len(), 43);
    assert!(!token.contains(['+', '/', '=']));
}
