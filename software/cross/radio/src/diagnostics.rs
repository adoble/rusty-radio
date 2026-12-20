/// Thefeature mem-report needs to be selectedfor this to report.

#[allow(unused_variables)]
pub fn report_memory(label: &str) {
    #[cfg(feature = "stats")]
    {
        let free = esp_alloc::HEAP.free();
        let used = esp_alloc::HEAP.used();

        defmt::info!("MEM {}: free={} used={}", label, free, used);
    }
}
