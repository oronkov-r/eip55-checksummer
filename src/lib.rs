//! EIP-55 checksum casing for 20-byte Ethereum addresses.

mod error;
mod keccak;

pub use error::AddressError;

/// Number of hex characters in a normalised address body.
pub const ADDRESS_HEX_LEN: usize = 40;

/// Strip the `0x` or `0X` prefix and reject empty input.
fn strip_prefix(input: &str) -> Result<&str, AddressError> {
    let trimmed = input.trim();
    if trimmed.is_empty() {
        return Err(AddressError::Empty);
    }
    match trimmed.strip_prefix("0x").or_else(|| trimmed.strip_prefix("0X")) {
        Some(body) => Ok(body),
        None => Err(AddressError::MissingPrefix),
    }
}

/// Lowercase the address body after checking its length and characters.
pub fn normalize(input: &str) -> Result<String, AddressError> {
    let body = strip_prefix(input)?;
    if body.len() != ADDRESS_HEX_LEN {
        return Err(AddressError::BadLength { found: body.len() });
    }

    let mut lowered = String::with_capacity(ADDRESS_HEX_LEN);
    for (position, ch) in body.chars().enumerate() {
        if !ch.is_ascii_hexdigit() {
            return Err(AddressError::BadCharacter { position, ch });
        }
        lowered.push(ch.to_ascii_lowercase());
    }
    Ok(lowered)
}

/// Hash the lowercase body and uppercase every letter whose hash nibble is
/// eight or higher, as described by EIP-55.
pub fn checksum(input: &str) -> Result<String, AddressError> {
    let lowered = normalize(input)?;
    let digest = keccak::keccak256(lowered.as_bytes());

    let mut output = String::with_capacity(ADDRESS_HEX_LEN + 2);
    output.push_str("0x");
    for (position, ch) in lowered.chars().enumerate() {
        let byte = digest[position / 2];
        let nibble = if position % 2 == 0 { byte >> 4 } else { byte & 0x0f };
        if ch.is_ascii_alphabetic() && nibble >= 8 {
            output.push(ch.to_ascii_uppercase());
        } else {
            output.push(ch);
        }
    }
    Ok(output)
}

/// Compare an address against its own checksum casing.
///
/// An all-lowercase address never matches, which is intentional: the point of
/// the check is to notice addresses that were typed without any casing.
pub fn is_checksummed(input: &str) -> Result<bool, AddressError> {
    let expected = checksum(input)?;
    Ok(input.trim() == expected)
}
