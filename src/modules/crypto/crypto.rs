use num_bigint::BigUint;
use rand::Rng;
use num_traits::FromPrimitive;
use sha2::{Sha256, Digest};

pub fn getRandBigUint(bits: usize) -> BigUint {
	let mut rng = rand::thread_rng();
	let bytes = (bits + 7) / 8;
	let mut random_bytes = vec![0u8; bytes];
	rng.fill(&mut random_bytes[..]);
	let extra_bits = (8 * bytes) - bits;
	if extra_bits > 0 {
	    random_bytes[0] &= 0xFF >> extra_bits;
	}
	BigUint::from_bytes_be(&random_bytes)
}

pub fn derive_key(x_value: BigUint) -> [u8; 32] {
    let bytes = x_value.to_bytes_be();
    let mut hasher = Sha256::new();
    hasher.update(&bytes);
    let result = hasher.finalize();
    result.into()
}