pub fn report_memory(label: &str) {
    let free = esp_alloc::HEAP.free();
    let used = esp_alloc::HEAP.used();

    defmt::info!("MEM {}: free={} used={}", label, free, used);
}
