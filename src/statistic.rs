#[derive(Debug, Default)]
pub struct UpdateStatistic {
    success: u32,
    failed: u32,
    total: u32,
}

impl UpdateStatistic {
    pub fn record_success(&mut self, count: u32) {
        self.success += count;
        self.total += count;
    }

    pub fn success(&self) -> u32 {
        self.success
    }

    pub fn total(&self) -> u32 {
        self.total
    }
}
