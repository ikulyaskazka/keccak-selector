pub fn keccak256(input: &[u8]) -> [u8; 32] {
    let mut state = [0u64; 25];
    let rate = 136usize;
    let mut offset = 0usize;

    while offset + rate <= input.len() {
        absorb(&mut state, &input[offset..offset + rate]);
        keccak_f(&mut state);
        offset += rate;
    }

    let mut last = [0u8; 136];
    let remainder = &input[offset..];
    last[..remainder.len()].copy_from_slice(remainder);
    last[remainder.len()] ^= 0x01;
    last[rate - 1] ^= 0x80;
    absorb(&mut state, &last);
    keccak_f(&mut state);

    let mut digest = [0u8; 32];
    for (i, lane) in state.iter().take(4).enumerate() {
        digest[i * 8..i * 8 + 8].copy_from_slice(&(*lane).to_le_bytes());
    }
    digest
}

fn absorb(state: &mut [u64; 25], block: &[u8]) {
    for (i, byte) in block.iter().enumerate() {
        state[i / 8] ^= (*byte as u64) << ((i % 8) * 8);
    }
}

fn keccak_f(state: &mut [u64; 25]) {
    for &round_constant in ROUND_CONSTANTS.iter() {
        theta(state);
        rho_pi(state);
        chi(state);
        state[0] ^= round_constant;
    }
}

fn theta(state: &mut [u64; 25]) {
    let mut c = [0u64; 5];
    for x in 0..5 {
        c[x] = state[x] ^ state[x + 5] ^ state[x + 10] ^ state[x + 15] ^ state[x + 20];
    }
    let mut d = [0u64; 5];
    for x in 0..5 {
        d[x] = c[(x + 4) % 5] ^ c[(x + 1) % 5].rotate_left(1);
    }
    for y in 0..5 {
        for x in 0..5 {
            state[x + 5 * y] ^= d[x];
        }
    }
}

fn rho_pi(state: &mut [u64; 25]) {
    let mut b = [0u64; 25];
    for y in 0..5 {
        for x in 0..5 {
            let index = x + 5 * y;
            let next_x = y;
            let next_y = (2 * x + 3 * y) % 5;
            b[next_x + 5 * next_y] = state[index].rotate_left(ROTATION[index]);
        }
    }
    *state = b;
}

fn chi(state: &mut [u64; 25]) {
    let mut b = [0u64; 25];
    b.copy_from_slice(&state[..]);
    for y in 0..5 {
        for x in 0..5 {
            let index = x + 5 * y;
            state[index] = b[index] ^ ((!b[(x + 1) % 5 + 5 * y]) & b[(x + 2) % 5 + 5 * y]);
        }
    }
}

const ROTATION: [u32; 25] = [
    0, 1, 62, 28, 27,
    36, 44, 6, 55, 20,
    3, 10, 43, 25, 39,
    41, 45, 15, 21, 8,
    18, 2, 61, 56, 14,
];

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
