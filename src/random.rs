use rand_core::{impls, RngCore};

pub struct CountingRng(u64);

impl CountingRng {
    pub fn new(initial_seed: u64) -> Self {
        Self(initial_seed)
    }

    pub fn seed(&mut self, data: &[u8]) {
        let (chunks, [..]) = data.as_chunks::<8>();
        for chunk in chunks {
            self.0 = self.0.wrapping_mul(u64::from_be_bytes(*chunk));
        }
    }
}

impl RngCore for CountingRng {
    fn next_u32(&mut self) -> u32 {
        self.next_u64() as u32
    }

    fn next_u64(&mut self) -> u64 {
        self.0 += 1;
        self.0
    }

    fn fill_bytes(&mut self, dst: &mut [u8]) {
        impls::fill_bytes_via_next(self, dst)
    }
}
