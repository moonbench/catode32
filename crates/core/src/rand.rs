pub fn xorshift32(state: &mut u32) -> u32 {
    let mut x = *state;
    if x == 0 {
        x = 1;
    }
    x ^= x << 13;
    x ^= x >> 17;
    x ^= x << 5;
    *state = x;
    x
}

/// Seed for a child entity's own RNG. Advances the parent once and hashes
/// the result (murmur3's fmix32), so the child's sequence is unrelated to
/// the parent's. Seeding with the parent's raw state would make each child
/// replay the parent's sequence a few draws along, so siblings would share
/// their random numbers.
pub fn child_seed(parent: &mut u32) -> u32 {
    let mut h = xorshift32(parent);
    h ^= h >> 16;
    h = h.wrapping_mul(0x85eb_ca6b);
    h ^= h >> 13;
    h = h.wrapping_mul(0xc2b2_ae35);
    h ^= h >> 16;
    h.max(1)
}

pub fn rand_f32(state: &mut u32) -> f32 {
    xorshift32(state) as f32 / u32::MAX as f32
}

pub fn rand_range_f32(state: &mut u32, lo: f32, hi: f32) -> f32 {
    lo + rand_f32(state) * (hi - lo)
}

pub fn rand_range_u32(state: &mut u32, lo: u32, hi_inclusive: u32) -> u32 {
    lo + xorshift32(state) % (hi_inclusive - lo + 1)
}

pub fn rand_bool(state: &mut u32, threshold_0_to_1: f32) -> bool {
    rand_f32(state) < threshold_0_to_1
}
