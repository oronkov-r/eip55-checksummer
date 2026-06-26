//! Minimal Keccak-256, used only for EIP-55 address hashing.
//!
//! EIP-55 predates the SHA-3 standard, so the padding byte here is `0x01`
//! rather than the `0x06` that `sha3_256` uses. The permutation itself is the
//! same in both cases.

/// Round constants for the iota step.
const ROUND_CONSTANTS: [u64; 24] = [
    0x0000000000000001,
    0x0000000000008082,
    0x800000000000808a,
    0x8000000080008000,
    0x000000000000808b,
    0x0000000080000001,
    0x8000000080008081,
    0x8000000000008009,
    0x000000000000008a,
    0x0000000000000088,
    0x0000000080008009,
    0x000000008000000a,
    0x000000008000808b,
    0x800000000000008b,
    0x8000000000008089,
    0x8000000000008003,
    0x8000000000008002,
    0x8000000000000080,
    0x000000000000800a,
    0x800000008000000a,
    0x8000000080008081,
    0x8000000000008080,
    0x0000000080000001,
    0x8000000080008008,
];

/// Rotation offsets, indexed as `x + 5 * y`.
const RHO: [u32; 25] = [
    0, 1, 62, 28, 27,
    36, 44, 6, 55, 20,
    3, 10, 43, 25, 39,
    41, 45, 15, 21, 8,
    18, 2, 61, 56, 14,
];

/// Bytes absorbed per permutation for a 256-bit output.
const RATE: usize = 136;

/// One Keccak-f[1600] permutation over the 25 lane state.
fn keccak_f(state: &mut [u64; 25]) {
    for round in 0..24 {
        // theta: mix each column into its neighbours.
        let mut column = [0u64; 5];
        for x in 0..5 {
            column[x] = state[x] ^ state[x + 5] ^ state[x + 10] ^ state[x + 15] ^ state[x + 20];
        }
        for x in 0..5 {
            let delta = column[(x + 4) % 5] ^ column[(x + 1) % 5].rotate_left(1);
            for y in 0..5 {
                state[x + 5 * y] ^= delta;
            }
        }

        // rho and pi: rotate each lane, then move it to its new position.
        let mut permuted = [0u64; 25];
        for x in 0..5 {
            for y in 0..5 {
                let lane = state[x + 5 * y].rotate_left(RHO[x + 5 * y]);
                permuted[y + 5 * ((2 * x + 3 * y) % 5)] = lane;
            }
        }

        // chi: the only non-linear step.
        for x in 0..5 {
            for y in 0..5 {
                let next = permuted[(x + 1) % 5 + 5 * y];
                let next_next = permuted[(x + 2) % 5 + 5 * y];
                state[x + 5 * y] = permuted[x + 5 * y] ^ ((!next) & next_next);
            }
        }

        // iota: break the symmetry between rounds.
        state[0] ^= ROUND_CONSTANTS[round];
    }
}

/// XOR one rate-sized block into the state.
fn absorb(state: &mut [u64; 25], block: &[u8]) {
    for lane_index in 0..RATE / 8 {
        let mut bytes = [0u8; 8];
        bytes.copy_from_slice(&block[lane_index * 8..lane_index * 8 + 8]);
        state[lane_index] ^= u64::from_le_bytes(bytes);
    }
}

/// Sponge construction for a 32-byte digest.
pub fn keccak256(input: &[u8]) -> [u8; 32] {
    let mut state = [0u64; 25];
    let mut offset = 0;

    while offset + RATE <= input.len() {
        absorb(&mut state, &input[offset..offset + RATE]);
        keccak_f(&mut state);
        offset += RATE;
    }

    let mut tail = [0u8; RATE];
    let rest = &input[offset..];
    tail[..rest.len()].copy_from_slice(rest);
    tail[rest.len()] ^= 0x01;
    tail[RATE - 1] ^= 0x80;
    absorb(&mut state, &tail);
    keccak_f(&mut state);

    let mut digest = [0u8; 32];
    for lane_index in 0..4 {
        digest[lane_index * 8..lane_index * 8 + 8]
            .copy_from_slice(&state[lane_index].to_le_bytes());
    }
    digest
}
