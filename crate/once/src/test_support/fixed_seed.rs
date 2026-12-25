use proptest::test_runner::{Config, RngSeed};

const SEED: u64 = 20_261_223;

pub(crate) fn fixed_seed() -> Config {
	Config {
		rng_seed: RngSeed::Fixed(SEED),
		..Config::default()
	}
}
