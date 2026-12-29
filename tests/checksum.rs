use eip55::{checksum, is_checksummed, normalize, AddressError};

#[test]
fn checksums_the_reference_vector() {
    let input = "0xfb6916095ca1df60bb79ce92ce3ea74c37c5d359";
    assert_eq!(
        checksum(input).expect("valid address"),
        "0xfB6916095ca1df60bB79Ce92cE3Ea74c37c5d359"
    );
}

#[test]
fn checksums_the_second_reference_vector() {
    let input = "0x5aaeb6053f3e94c9b9a09f33669435e7ef1beaed";
    assert_eq!(
        checksum(input).expect("valid address"),
        "0x5aAeb6053F3E94C9b9A09f33669435E7Ef1BeAed"
    );
}

#[test]
fn keeps_an_all_caps_address_caps() {
    let input = "0x52908400098527886E0F7030069857D2E4169EE7";
    assert_eq!(
        checksum(input).expect("valid address"),
        "0x52908400098527886E0F7030069857D2E4169EE7"
    );
}

#[test]
fn normalises_mixed_case_and_uppercase_prefix() {
    assert_eq!(
        normalize("0XFB6916095CA1DF60BB79CE92CE3EA74C37C5D359").expect("valid address"),
        "fb6916095ca1df60bb79ce92ce3ea74c37c5d359"
    );
}

#[test]
fn trims_surrounding_whitespace() {
    assert_eq!(
        checksum("  0xfb6916095ca1df60bb79ce92ce3ea74c37c5d359  ").expect("valid address"),
        "0xfB6916095ca1df60bB79Ce92cE3Ea74c37c5d359"
    );
}

#[test]
fn rejects_a_missing_prefix() {
    let err = checksum("fb6916095ca1df60bb79ce92ce3ea74c37c5d359").unwrap_err();
    assert_eq!(err, AddressError::MissingPrefix);
}

#[test]
fn rejects_a_short_address() {
    let err = checksum("0xfb6916").unwrap_err();
    assert_eq!(err, AddressError::BadLength { found: 6 });
}

#[test]
fn reports_the_position_of_a_bad_character() {
    let err = checksum("0xfb6916095ca1df60bb79ce92ce3ea74c37c5d35z").unwrap_err();
    assert_eq!(err, AddressError::BadCharacter { position: 39, ch: 'z' });
}

#[test]
fn rejects_an_empty_argument() {
    let err = checksum("   ").unwrap_err();
    assert_eq!(err, AddressError::Empty);
}

#[test]
fn check_mode_accepts_a_correctly_cased_address() {
    assert!(is_checksummed("0xfB6916095ca1df60bB79Ce92cE3Ea74c37c5d359").expect("valid address"));
}

#[test]
fn check_mode_rejects_a_lowercase_address() {
    assert!(!is_checksummed("0xfb6916095ca1df60bb79ce92ce3ea74c37c5d359").expect("valid address"));
}
